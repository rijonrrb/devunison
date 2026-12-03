use super::*;
use reqwest::header::{ETAG, IF_MODIFIED_SINCE, IF_NONE_MATCH, LAST_MODIFIED};
use std::cell::RefCell;
const MAX_FEEDS: usize = 96;
const MAX_BATCH: usize = 64 * 1024 * 1024;

#[derive(Clone)]
struct Feed {
    body: String,
    etag: Option<String>,
    modified: Option<String>,
}
struct Session {
    db: Connection,
    pending: Vec<(String, Feed)>,
}
pub(crate) struct FeedStore(RefCell<Session>);
impl FeedStore {
    pub(crate) fn open(path: &Path) -> Result<Self> {
        let db = Connection::open(path).map_err(|_| Error::Cache)?;
        db.busy_timeout(Duration::from_secs(3))
            .map_err(|_| Error::Cache)?;
        db.execute_batch("CREATE TABLE IF NOT EXISTS http_feed_cache (provider TEXT NOT NULL, url TEXT NOT NULL, body TEXT NOT NULL, etag TEXT, modified TEXT, PRIMARY KEY(provider,url));").map_err(|_| Error::Cache)?;
        Ok(Self(RefCell::new(Session {
            db,
            pending: Vec::new(),
        })))
    }
    pub(crate) fn clear(&self) {
        self.0.borrow_mut().pending.clear();
    }
    fn read(&self, p: Provider, url: &str) -> Result<Option<Feed>> {
        let s = self.0.borrow();
        let mut stmt = s.db.prepare("SELECT body,etag,modified FROM http_feed_cache WHERE provider=?1 AND url=?2 AND length(CAST(body AS BLOB))<=?3").map_err(|_|Error::Cache)?;
        let mut rows = stmt
            .query(params![p.id(), url, MAX_BODY as i64])
            .map_err(|_| Error::Cache)?;
        if let Some(r) = rows.next().map_err(|_| Error::Cache)? {
            let body: String = r.get(0).map_err(|_| Error::Cache)?;
            let etag: Option<String> = r.get(1).map_err(|_| Error::Cache)?;
            let modified: Option<String> = r.get(2).map_err(|_| Error::Cache)?;
            Ok(Some(Feed {
                body,
                etag: etag.filter(|v| valid_header(v)),
                modified: modified.filter(|v| valid_header(v)),
            }))
        } else {
            Ok(None)
        }
    }
    pub(crate) fn fetch(&self, client: &Client, p: Provider, url: &str) -> Result<String> {
        let cached = self.read(p, url)?;
        let feed = request(client, url, cached.as_ref())?;
        let body = feed.body.clone();
        let mut s = self.0.borrow_mut();
        if s.pending.len() >= MAX_FEEDS
            || s.pending
                .iter()
                .map(|(_, f)| f.body.len())
                .sum::<usize>()
                .saturating_add(body.len())
                > MAX_BATCH
        {
            return Err(Error::Invalid);
        }
        s.pending.push((url.into(), feed));
        Ok(body)
    }
    pub(crate) fn commit(&self, p: Provider) -> Result<()> {
        let mut s = self.0.borrow_mut();
        let pending = std::mem::take(&mut s.pending);
        let tx = s.db.transaction().map_err(|_| Error::Cache)?;
        // Replace only this provider's complete validated feed batch; bound historical storage.
        tx.execute("DELETE FROM http_feed_cache WHERE provider=?1", [p.id()])
            .map_err(|_| Error::Cache)?;
        for (url, f) in pending {
            tx.execute("INSERT OR REPLACE INTO http_feed_cache(provider,url,body,etag,modified) VALUES(?1,?2,?3,?4,?5)",params![p.id(),url,f.body,f.etag,f.modified]).map_err(|_|Error::Cache)?;
        }
        tx.commit().map_err(|_| Error::Cache)
    }
}
fn valid_header(v: &str) -> bool {
    !v.is_empty() && v.len() <= 1024 && reqwest::header::HeaderValue::from_str(v).is_ok()
}
fn request(client: &Client, url: &str, cached: Option<&Feed>) -> Result<Feed> {
    let mut req = metadata_request(client, url);
    let mut conditional = false;
    if let Some(f) = cached {
        if let Some(v) = f.etag.as_ref().filter(|v| valid_header(v)) {
            req = req.header(IF_NONE_MATCH, v);
            conditional = true;
        }
        if let Some(v) = f.modified.as_ref().filter(|v| valid_header(v)) {
            req = req.header(IF_MODIFIED_SINCE, v);
            conditional = true;
        }
    }
    let response = req.send().map_err(|_| Error::Network)?;
    if response.status().as_u16() == 304 {
        return if conditional {
            cached.cloned().ok_or(Error::Invalid)
        } else {
            Err(Error::Invalid)
        };
    }
    if response.status().as_u16() == 429
        || (response.status().as_u16() == 403
            && response
                .headers()
                .get("x-ratelimit-remaining")
                .and_then(|v| v.to_str().ok())
                == Some("0"))
    {
        return Err(Error::RateLimited);
    }
    if response.status().as_u16() != 200 {
        return Err(Error::Network);
    }
    if response
        .content_length()
        .is_some_and(|n| n > MAX_BODY as u64)
    {
        return Err(Error::Invalid);
    }
    let get_header = |name| {
        response
            .headers()
            .get(name)
            .and_then(|v| v.to_str().ok())
            .filter(|v| valid_header(v))
            .map(str::to_owned)
    };
    let etag = get_header(ETAG);
    let modified = get_header(LAST_MODIFIED);
    let mut bytes = Vec::new();
    response
        .take(MAX_BODY as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Error::Network)?;
    if bytes.len() > MAX_BODY {
        return Err(Error::Invalid);
    }
    let body = String::from_utf8(bytes).map_err(|_| Error::Invalid)?;
    Ok(Feed {
        body,
        etag,
        modified,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{BufRead, BufReader, Write},
        net::TcpListener,
    };
    fn server(
        response: &'static str,
        expect: &'static str,
    ) -> (String, std::thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/feed", listener.local_addr().unwrap());
        let job = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut reader = BufReader::new(&socket);
            let mut headers = String::new();
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap() == 0 || line == "\r\n" {
                    break;
                }
                headers.push_str(&line);
            }
            assert!(headers.to_ascii_lowercase().contains(expect));
            socket.write_all(response.as_bytes()).unwrap();
        });
        (url, job)
    }
    #[test]
    fn conditional_304_reuses_previous_body() {
        let c = Client::builder()
            .timeout(Duration::from_secs(5))
            .build()
            .unwrap();
        let (url,j)=server("HTTP/1.1 200 OK\r\nContent-Length: 2\r\nETag: \"abc\"\r\nLast-Modified: Wed, 02 Dec 2026 00:00:00 GMT\r\nConnection: close\r\n\r\n{}","get /feed");
        let old = request(&c, &url, None).unwrap();
        j.join().unwrap();
        let (url, j) = server(
            "HTTP/1.1 304 Not Modified\r\nConnection: close\r\n\r\n",
            "if-none-match: \"abc\"",
        );
        let v = request(&c, &url, Some(&old)).unwrap();
        j.join().unwrap();
        assert_eq!(v.body, "{}");
        assert_eq!(v.etag, old.etag);
    }
    #[test]
    fn conditional_changed_body_and_no_validator() {
        let c = Client::builder()
            .timeout(Duration::from_secs(5))
            .build()
            .unwrap();
        let old = Feed {
            body: "old".into(),
            etag: None,
            modified: Some("Wed, 02 Dec 2026 00:00:00 GMT".into()),
        };
        let (url, j) = server(
            "HTTP/1.1 200 OK\r\nContent-Length: 3\r\nConnection: close\r\n\r\nnew",
            "if-modified-since:",
        );
        let v = request(&c, &url, Some(&old)).unwrap();
        j.join().unwrap();
        assert_eq!(v.body, "new");
        assert!(v.modified.is_none());
        let (url, j) = server(
            "HTTP/1.1 304 Not Modified\r\nConnection: close\r\n\r\n",
            "get /feed",
        );
        assert!(request(&c, &url, None).is_err());
        j.join().unwrap();
    }
    #[test]
    fn uncommitted_batch_does_not_replace_validated_feed() {
        let store = FeedStore::open(Path::new(":memory:")).unwrap();
        let u = "https://nodejs.org/dist/index.json";
        store.0.borrow_mut().pending.push((
            u.into(),
            Feed {
                body: "good".into(),
                etag: Some("\"a\"".into()),
                modified: None,
            },
        ));
        store.commit(Provider::Node).unwrap();
        store.0.borrow_mut().pending.push((
            u.into(),
            Feed {
                body: "bad".into(),
                etag: Some("\"b\"".into()),
                modified: None,
            },
        ));
        store.clear();
        assert_eq!(store.read(Provider::Node, u).unwrap().unwrap().body, "good");
        assert!(store.read(Provider::Go, u).unwrap().is_none());
    }
    #[test]
    fn github_rate_limit_403_is_not_generic_network_error() {
        let c = Client::builder()
            .timeout(Duration::from_secs(5))
            .build()
            .unwrap();
        let (url,j)=server("HTTP/1.1 403 Forbidden\r\nX-RateLimit-Remaining: 0\r\nContent-Length: 0\r\nConnection: close\r\n\r\n","get /feed");
        assert!(matches!(request(&c, &url, None), Err(Error::RateLimited)));
        j.join().unwrap();
        let (url, j) = server(
            "HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            "get /feed",
        );
        assert!(matches!(request(&c, &url, None), Err(Error::Network)));
        j.join().unwrap();
    }
}
