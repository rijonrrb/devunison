//! Supplemental metadata observations. Never used for installer selection or command execution.
use super::{catalog, latest, now, Cache, Error, Result};
use reqwest::blocking::Client;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Read,
    path::Path,
    time::Duration,
};
const DAY: u64 = 86400;
const MAX_OBSERVATION: usize = 2 * 1024 * 1024;
#[derive(Clone, Debug, Deserialize)]
struct Spec {
    id: String,
    kind: String,
    source: String,
    key: String,
    scope: String,
}
fn specs() -> Result<Vec<Spec>> {
    let specs: Vec<Spec> =
        serde_json::from_str(include_str!("../../../catalog/supplemental-sources.json"))
            .map_err(|_| Error::Invalid)?;
    let catalog = catalog()?;
    let mut ids = BTreeSet::new();
    for s in &specs {
        if !ids.insert(&s.id)
            || !catalog.entries.iter().any(|e| e.id == s.id)
            || s.scope.len() > 300
        {
            return Err(Error::Invalid);
        }
        if s.kind == "alias" {
            if !catalog
                .entries
                .iter()
                .any(|e| e.id == s.source && e.provider.is_some())
            {
                return Err(Error::Invalid);
            }
        } else if !super::safe_https(&s.source) {
            return Err(Error::Invalid);
        }
    }
    Ok(specs)
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Observation {
    pub entry: String,
    pub source: String,
    pub scope: String,
    pub confidence: String,
    pub version: Option<String>,
    pub fetched_at: Option<u64>,
    pub status: String,
    pub error: Option<String>,
}
#[derive(Clone, Debug, Serialize)]
pub struct DailyStatus {
    pub enabled: bool,
    pub sources: usize,
    pub attempted_today: usize,
    pub last_attempt: Option<u64>,
}
#[derive(Clone, Debug, Serialize)]
pub struct ObservationSet {
    pub observations: Vec<Observation>,
    pub daily: DailyStatus,
}
fn level(s: &Spec) -> &'static str {
    match s.kind.as_str() {
        "dart" | "zig" | "maven" | "apple" => "official_metadata",
        "brew" | "cask" | "cpan" | "eol" | "gem" => "third_party_metadata",
        "alias" => "related_release",
        _ => "reference_only",
    }
}
fn version(v: &str) -> Option<String> {
    let v = v.strip_prefix('v').unwrap_or(v);
    if v.is_empty()
        || v.len() > 80
        || !v.as_bytes()[0].is_ascii_digit()
        || !v
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._+-".contains(&b))
        || !v.contains('.')
    {
        return None;
    }
    Some(v.into())
}
fn stable_numeric(v: &str) -> Option<Vec<u64>> {
    let pieces: Vec<_> = v.split('.').collect();
    if !(2..=5).contains(&pieces.len()) {
        return None;
    }
    pieces
        .into_iter()
        .map(|s| {
            if s.is_empty() || s.len() > 9 || !s.bytes().all(|b| b.is_ascii_digit()) {
                None
            } else {
                s.parse().ok()
            }
        })
        .collect()
}
fn latest_numeric<'a>(rows: impl Iterator<Item = &'a str>) -> Option<String> {
    rows.filter_map(|v| Some((stable_numeric(v)?, v)))
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(_, v)| v.into())
}
fn parse(s: &Spec, body: &str) -> Result<String> {
    if s.kind == "maven" {
        use quick_xml::{events::Event, Reader};
        let mut r = Reader::from_str(body);
        r.config_mut().trim_text(true);
        let mut path: Vec<String> = vec![];
        let mut rows = vec![];
        let mut group = None;
        let mut artifact = None;
        let mut eof = false;
        for _ in 0..100000 {
            match r.read_event().map_err(|_| Error::Invalid)? {
                Event::Start(e) => {
                    if path.len() >= 12 {
                        return Err(Error::Invalid);
                    }
                    path.push(e.local_name().as_ref().to_owned());
                }
                Event::End(_) => {
                    path.pop().ok_or(Error::Invalid)?;
                }
                Event::Text(t) => {
                    let p: Vec<_> = path.iter().map(String::as_str).collect();
                    let value = t.as_ref();
                    if p == ["metadata", "groupId"] {
                        group = Some(value.to_owned())
                    } else if p == ["metadata", "artifactId"] {
                        artifact = Some(value.to_owned())
                    } else if p == ["metadata", "versioning", "versions", "version"] {
                        if rows.len() >= 10000 {
                            return Err(Error::Invalid);
                        }
                        rows.push(value.to_owned())
                    }
                }
                Event::DocType(_) | Event::GeneralRef(_) | Event::PI(_) => {
                    return Err(Error::Invalid)
                }
                Event::Eof => {
                    eof = true;
                    break;
                }
                _ => {}
            }
        }
        if !eof
            || !path.is_empty()
            || format!(
                "{}/{}",
                group.unwrap_or_default(),
                artifact.unwrap_or_default()
            ) != s.key
        {
            return Err(Error::Invalid);
        }
        return latest_numeric(rows.iter().map(String::as_str)).ok_or(Error::Invalid);
    }
    let v: Value = serde_json::from_str(body).map_err(|_| Error::Invalid)?;
    let raw = match s.kind.as_str() {
        "dart" => v["version"]
            .as_str()
            .filter(|x| stable_numeric(x).is_some()),
        "zig" => {
            return latest_numeric(
                v.as_object()
                    .ok_or(Error::Invalid)?
                    .keys()
                    .map(String::as_str),
            )
            .ok_or(Error::Invalid)
        }
        "brew" => {
            if v["name"].as_str() != Some(&s.key) || v["disabled"] == true {
                return Err(Error::Invalid);
            }
            v["versions"]["stable"].as_str()
        }
        "cask" => {
            if v["token"].as_str() != Some(&s.key) || v["disabled"] == true {
                return Err(Error::Invalid);
            }
            v["version"].as_str().and_then(|x| x.split(',').next())
        }
        "cpan" => {
            if v["distribution"].as_str() != Some(&s.key)
                || v["status"] != "latest"
                || v["authorized"] != true
                || v["deprecated"] == true
            {
                return Err(Error::Invalid);
            }
            v["version"].as_str()
        }
        "gem" => {
            if v["name"].as_str() != Some(&s.key) {
                return Err(Error::Invalid);
            }
            v["version"].as_str()
        }
        "apple" => {
            let row = v["results"]
                .as_array()
                .filter(|a| a.len() == 1)
                .and_then(|a| a.first())
                .ok_or(Error::Invalid)?;
            if row["trackId"].as_u64().map(|x| x.to_string()).as_deref() != Some(&s.key) {
                return Err(Error::Invalid);
            }
            row["version"].as_str()
        }
        "eol" => {
            let result = &v["result"];
            if result["name"].as_str() != Some(&s.key) {
                return Err(Error::Invalid);
            }
            let values = result["releases"].as_array().ok_or(Error::Invalid)?;
            // SQL Server publishes build strings followed by CU/GDR annotations. Compare
            // the numeric build part only; never silently select an obsolete numeric-only row.
            if s.key == "mssqlserver" {
                return latest_numeric(
                    values
                        .iter()
                        .filter_map(|r| r["latest"]["name"].as_str())
                        .filter_map(|v| v.split_whitespace().next()),
                )
                .ok_or(Error::Invalid);
            }
            return latest_numeric(values.iter().filter_map(|r| r["latest"]["name"].as_str()))
                .ok_or(Error::Invalid);
        }
        _ => return Err(Error::Invalid),
    };
    raw.and_then(version).ok_or(Error::Invalid)
}
pub struct Daily {
    db: Connection,
}
impl Daily {
    pub fn open(path: &Path) -> Result<Self> {
        let db = Connection::open(path).map_err(|_| Error::Cache)?;
        db.busy_timeout(Duration::from_secs(5))
            .map_err(|_| Error::Cache)?;
        db.execute_batch("CREATE TABLE IF NOT EXISTS catalog_daily_setting(id INTEGER PRIMARY KEY CHECK(id=1),enabled INTEGER NOT NULL); INSERT OR IGNORE INTO catalog_daily_setting VALUES(1,0); CREATE TABLE IF NOT EXISTS catalog_daily_attempt(source TEXT PRIMARY KEY,attempted_at INTEGER NOT NULL); CREATE TABLE IF NOT EXISTS catalog_observation(source TEXT PRIMARY KEY,version TEXT,fetched_at INTEGER,error TEXT); CREATE TABLE IF NOT EXISTS source_retry(host TEXT PRIMARY KEY,retry_at INTEGER NOT NULL);").map_err(|_|Error::Cache)?;
        Ok(Self { db })
    }
    pub fn enabled(&self) -> Result<bool> {
        self.db
            .query_row(
                "SELECT enabled FROM catalog_daily_setting WHERE id=1",
                [],
                |r| r.get::<_, bool>(0),
            )
            .map_err(|_| Error::Cache)
    }
    pub fn set_enabled(&self, enabled: bool) -> Result<()> {
        self.db
            .execute(
                "UPDATE catalog_daily_setting SET enabled=?1 WHERE id=1",
                [enabled],
            )
            .map_err(|_| Error::Cache)?;
        Ok(())
    }
    fn claim(&self, key: &str, t: u64) -> Result<bool> {
        let t = i64::try_from(t).map_err(|_| Error::Invalid)?;
        Ok(self.db.execute("INSERT INTO catalog_daily_attempt(source,attempted_at) VALUES(?1,?2) ON CONFLICT(source) DO UPDATE SET attempted_at=excluded.attempted_at WHERE catalog_daily_attempt.attempted_at<=?2-86400 OR catalog_daily_attempt.attempted_at>?2+86400",params![key,t]).map_err(|_|Error::Cache)?==1)
    }
    fn due(&self, key: &str, t: u64) -> Result<bool> {
        let old = self.db.query_row(
            "SELECT attempted_at FROM catalog_daily_attempt WHERE source=?1",
            [key],
            |r| r.get::<_, i64>(0),
        );
        match old {
            Ok(n) => {
                Ok(n < 0 || t.saturating_sub(n as u64) >= DAY || n as u64 > t.saturating_add(DAY))
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(true),
            Err(_) => Err(Error::Cache),
        }
    }
    pub fn claim_provider(&self, p: super::Provider, t: u64) -> Result<bool> {
        self.claim(&format!("primary:{}", p.id()), t)
    }
    pub fn status(&self, t: u64) -> Result<DailyStatus> {
        let mut keys: BTreeSet<String> = super::Provider::ALL
            .iter()
            .map(|p| format!("primary:{}", p.id()))
            .collect();
        for s in specs()? {
            if !matches!(s.kind.as_str(), "alias" | "reference") {
                keys.insert(s.source);
            }
        }
        let mut attempted = 0;
        for key in &keys {
            if !self.due(key, t)? {
                attempted += 1
            }
        }
        let last = self
            .db
            .query_row(
                "SELECT max(attempted_at) FROM catalog_daily_attempt",
                [],
                |r| r.get::<_, Option<i64>>(0),
            )
            .map_err(|_| Error::Cache)?
            .and_then(|n| u64::try_from(n).ok());
        Ok(DailyStatus {
            enabled: self.enabled()?,
            sources: keys.len(),
            attempted_today: attempted,
            last_attempt: last,
        })
    }
    fn cached(&self, s: &Spec, t: u64) -> Result<Observation> {
        let (v, f, e) = match self.db.query_row(
            "SELECT version,fetched_at,error FROM catalog_observation WHERE source=?1",
            [&s.source],
            |r| {
                Ok((
                    r.get::<_, Option<String>>(0)?,
                    r.get::<_, Option<i64>>(1)?,
                    r.get::<_, Option<String>>(2)?,
                ))
            },
        ) {
            Ok(v) => v,
            Err(rusqlite::Error::QueryReturnedNoRows) => (None, None, None),
            Err(_) => return Err(Error::Cache),
        };
        let v = v.and_then(|x| version(&x));
        let f = f.and_then(|n| u64::try_from(n).ok());
        let status = if v.is_some() {
            if e.is_none() && f.is_some_and(|x| x <= t && t - x < DAY) {
                "fresh"
            } else {
                "stale"
            }
        } else if e.is_some() {
            "unavailable"
        } else {
            "not_checked"
        };
        Ok(Observation {
            entry: s.id.clone(),
            source: s.source.clone(),
            scope: s.scope.clone(),
            confidence: level(s).into(),
            version: v,
            fetched_at: f,
            status: status.into(),
            error: e,
        })
    }
    pub fn observations(&self, path: &Path, t: u64) -> Result<ObservationSet> {
        let catalog = catalog()?;
        let cache = Cache::open(path)?;
        let mut observations = vec![];
        for s in specs()? {
            if s.kind == "reference" {
                observations.push(Observation {
                    entry: s.id,
                    source: s.source,
                    scope: s.scope,
                    confidence: "reference_only".into(),
                    version: None,
                    fetched_at: None,
                    status: "not_applicable".into(),
                    error: None,
                });
                continue;
            }
            if s.kind == "alias" {
                let p = catalog
                    .entries
                    .iter()
                    .find(|e| e.id == s.source)
                    .and_then(|e| e.provider)
                    .ok_or(Error::Invalid)?;
                let view = cache.read(p, t)?;
                let version = view
                    .snapshot
                    .as_ref()
                    .and_then(|snap| latest(snap, false))
                    .map(|r| r.version.clone());
                observations.push(Observation {
                    entry: s.id,
                    source: p.source().into(),
                    scope: s.scope,
                    confidence: "related_release".into(),
                    version,
                    fetched_at: view.snapshot.as_ref().map(|snap| snap.fetched_at),
                    status: view.status,
                    error: view.error,
                });
                continue;
            }
            observations.push(self.cached(&s, t)?);
        }
        Ok(ObservationSet {
            observations,
            daily: self.status(t)?,
        })
    }
    fn refresh_one(&self, s: &Spec, t: u64, client: &Client) -> Result<()> {
        let host = reqwest::Url::parse(&s.source)
            .map_err(|_| Error::Invalid)?
            .host_str()
            .ok_or(Error::Invalid)?
            .to_owned();
        let retry = self.db.query_row(
            "SELECT retry_at FROM source_retry WHERE host=?1",
            [&host],
            |r| r.get::<_, i64>(0),
        );
        match retry {
            Ok(n) if n > t as i64 => return Ok(()),
            Ok(_) | Err(rusqlite::Error::QueryReturnedNoRows) => {}
            Err(_) => return Err(Error::Cache),
        }
        if !self.claim(&s.source, t)? {
            return Ok(());
        }
        let result = (|| {
            let response = client.get(&s.source).send().map_err(|_| Error::Network)?;
            if response.status().as_u16() == 429
                || response.status().as_u16() == 403
                    && response
                        .headers()
                        .get("x-ratelimit-remaining")
                        .and_then(|x| x.to_str().ok())
                        == Some("0")
            {
                return Err(Error::RateLimited);
            }
            if !response.status().is_success() {
                return Err(Error::Network);
            }
            if response
                .content_length()
                .is_some_and(|n| n > MAX_OBSERVATION as u64)
            {
                return Err(Error::Invalid);
            }
            let mut bytes = vec![];
            response
                .take(MAX_OBSERVATION as u64 + 1)
                .read_to_end(&mut bytes)
                .map_err(|_| Error::Network)?;
            if bytes.len() > MAX_OBSERVATION {
                return Err(Error::Invalid);
            }
            parse(s, std::str::from_utf8(&bytes).map_err(|_| Error::Invalid)?)
        })();
        match result {
            Ok(v) => {
                self.db.execute("INSERT INTO catalog_observation(source,version,fetched_at,error) VALUES(?1,?2,?3,NULL) ON CONFLICT(source) DO UPDATE SET version=excluded.version,fetched_at=excluded.fetched_at,error=NULL",params![s.source,v,t as i64]).map_err(|_|Error::Cache)?;
            }
            Err(e) => {
                if matches!(e, Error::RateLimited) {
                    self.db.execute("INSERT INTO source_retry(host,retry_at) VALUES(?1,?2) ON CONFLICT(host) DO UPDATE SET retry_at=max(retry_at,excluded.retry_at)",params![host,t.saturating_add(3600) as i64]).map_err(|_|Error::Cache)?;
                }
                self.db.execute("INSERT INTO catalog_observation(source,error) VALUES(?1,?2) ON CONFLICT(source) DO UPDATE SET error=excluded.error",params![s.source,e.to_string()]).map_err(|_|Error::Cache)?;
            }
        }
        Ok(())
    }

    pub fn refresh_entry(&self, entry: &str) -> Result<()> {
        let s = specs()?
            .into_iter()
            .find(|s| s.id == entry)
            .ok_or(Error::Invalid)?;
        if matches!(s.kind.as_str(), "reference" | "alias") {
            return Ok(());
        }
        let client = Client::builder()
            .user_agent("DevUnison/0.3 metadata observation")
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(20))
            .connect_timeout(Duration::from_secs(8))
            .build()
            .map_err(|_| Error::Network)?;
        self.refresh_one(&s, now(), &client)
    }

    pub fn related_provider(&self, entry: &str) -> Result<Option<super::Provider>> {
        let s = specs()?
            .into_iter()
            .find(|s| s.id == entry)
            .ok_or(Error::Invalid)?;
        if s.kind != "alias" {
            return Ok(None);
        }
        Ok(Some(
            catalog()?
                .entries
                .iter()
                .find(|e| e.id == s.source)
                .and_then(|e| e.provider)
                .ok_or(Error::Invalid)?,
        ))
    }
    pub fn refresh_supplemental(&self, only_if_enabled: bool) -> Result<()> {
        let client = Client::builder()
            .user_agent("DevUnison/0.3 metadata observation")
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(20))
            .connect_timeout(Duration::from_secs(8))
            .build()
            .map_err(|_| Error::Network)?;
        let mut unique = BTreeMap::new();
        for s in specs()? {
            if !matches!(s.kind.as_str(), "alias" | "reference") {
                unique.entry(s.source.clone()).or_insert(s);
            }
        }
        for s in unique.values() {
            if only_if_enabled && !self.enabled()? {
                break;
            }
            self.refresh_one(s, now(), &client)?;
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coverage_and_parser_scope() {
        let catalog = catalog().unwrap();
        let specs = specs().unwrap();
        for e in catalog.entries.iter().filter(|e| e.provider.is_none()) {
            assert!(specs.iter().any(|s| s.id == e.id), "missing {}", e.id);
        }
        let s = specs.iter().find(|s| s.id == "ruby").unwrap();
        assert_eq!(
            parse(
                s,
                r#"{"name":"ruby","versions":{"stable":"4.0.1"},"url":"https://evil.invalid"}"#
            )
            .unwrap(),
            "4.0.1"
        );
        assert!(parse(s, r#"{"name":"other","versions":{"stable":"4.0.1"}}"#).is_err());
        let z = specs.iter().find(|s| s.id == "zig").unwrap();
        assert_eq!(
            parse(
                z,
                r#"{"master":{"version":"99.0.0-dev"},"0.17.2":{},"0.17.10":{}}"#
            )
            .unwrap(),
            "0.17.10"
        );
    }
    #[test]
    fn daily_claim_and_last_good() {
        let db = Daily {
            db: Connection::open_in_memory().unwrap(),
        };
        db.db.execute_batch("CREATE TABLE catalog_daily_attempt(source TEXT PRIMARY KEY,attempted_at INTEGER NOT NULL);CREATE TABLE catalog_observation(source TEXT PRIMARY KEY,version TEXT,fetched_at INTEGER,error TEXT);").unwrap();
        assert!(db.claim("test", 100000).unwrap());
        assert!(!db.claim("test", 100001).unwrap());
        assert!(db.claim("test", 186400).unwrap());
        let s = specs()
            .unwrap()
            .into_iter()
            .find(|s| s.id == "ruby")
            .unwrap();
        db.db
            .execute(
                "INSERT INTO catalog_observation VALUES(?1,'4.0.1',100000,'offline')",
                [&s.source],
            )
            .unwrap();
        let obs = db.cached(&s, 100001).unwrap();
        assert_eq!(obs.version.as_deref(), Some("4.0.1"));
        assert_eq!(obs.status, "stale");
        assert_eq!(obs.confidence, "third_party_metadata");
    }

    #[test]
    fn sql_build_annotations_and_registry_identity() {
        let specs = specs().unwrap();
        let sql = specs.iter().find(|s| s.id == "sql-server").unwrap();
        assert_eq!(parse(sql,r#"{"result":{"name":"mssqlserver","releases":[{"latest":{"name":"9.0.2233"}},{"latest":{"name":"17.0.5065.9 CU11"}},{"latest":{"name":"16.0.1234.5 GDR"}}]}}"#).unwrap(),"17.0.5065.9");
        let ruby = specs.iter().find(|s| s.id == "rubygems").unwrap();
        assert_eq!(
            parse(ruby, r#"{"name":"rubygems-update","version":"4.1.1"}"#).unwrap(),
            "4.1.1"
        );
        assert!(parse(ruby, r#"{"name":"wrong-gem","version":"4.1.1"}"#).is_err());
        let love = specs.iter().find(|s| s.id == "love").unwrap();
        assert_eq!(
            parse(love, r#"{"token":"love","version":"11.5"}"#).unwrap(),
            "11.5"
        );
    }
}
