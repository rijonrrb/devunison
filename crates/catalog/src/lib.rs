#![forbid(unsafe_code)]
use reqwest::{blocking::Client, Url};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::HashSet,
    io::Read,
    path::Path,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
mod http_cache;
pub mod providers;
pub const MAX_BODY: usize = 24 * 1024 * 1024;
pub const TTL: u64 = 6 * 3600;
pub const RETRY: u64 = 300;
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Invalid catalog or provider response")]
    Invalid,
    #[error("Provider unavailable")]
    Network,
    #[error("Provider rate limited")]
    RateLimited,
    #[error("Local cache unavailable")]
    Cache,
    #[error("Invalid metadata signature")]
    Signature,
}
pub type Result<T> = std::result::Result<T, Error>;
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub tier: u8,
    pub provider: Option<Provider>,
    pub docs: Option<String>,
    pub language: Option<String>,
    pub requires: Vec<String>,
    pub support: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    pub schema_version: u32,
    pub revision: String,
    pub entries: Vec<Entry>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Provider {
    Node,
    Go,
    Flutter,
    Composer,
    Dotnet,
    Jdk,
    Python,
    Php,
    Rust,
}
impl Provider {
    pub const ALL: [Self; 9] = [
        Self::Node,
        Self::Go,
        Self::Flutter,
        Self::Composer,
        Self::Dotnet,
        Self::Jdk,
        Self::Python,
        Self::Php,
        Self::Rust,
    ];
    pub fn id(self) -> &'static str {
        match self {
            Self::Node => "node",
            Self::Go => "go",
            Self::Flutter => "flutter",
            Self::Composer => "composer",
            Self::Dotnet => "dotnet",
            Self::Jdk => "jdk",
            Self::Python => "python",
            Self::Php => "php",
            Self::Rust => "rust",
        }
    }
    pub fn source(self) -> &'static str {
        match self{Self::Node=>"https://nodejs.org/dist/index.json",Self::Go=>"https://go.dev/dl/?mode=json&include=all",Self::Flutter=>"https://storage.googleapis.com/flutter_infra_release/releases/releases_windows.json",Self::Composer=>"https://getcomposer.org/versions",Self::Dotnet=>"https://builds.dotnet.microsoft.com/dotnet/release-metadata/releases-index.json",Self::Jdk=>"https://api.adoptium.net/v3/info/available_releases",Self::Python=>"https://www.python.org/api/v2/downloads/release/?limit=1000",Self::Php=>"https://www.php.net/releases/index.php?json&max=5",Self::Rust=>"https://static.rust-lang.org/dist/channel-rust-stable.toml"}
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Channel {
    Stable,
    Lts,
    Preview,
    Beta,
    Rc,
    Alpha,
    Dev,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Asset {
    pub os: String,
    pub arch: String,
    pub url: String,
    pub size: Option<u64>,
    pub checksum: Option<String>,
    pub checksum_url: Option<String>,
    pub signature_url: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Release {
    pub version: String,
    pub channel: Channel,
    pub date: Option<String>,
    pub eol: Option<String>,
    pub notes: Option<String>,
    pub assets: Vec<Asset>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub schema_version: u32,
    pub provider: Provider,
    pub source: String,
    pub fetched_at: u64,
    pub releases: Vec<Release>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct View {
    pub provider: Provider,
    pub status: String,
    pub error: Option<String>,
    pub snapshot: Option<Snapshot>,
    pub retry_at: Option<u64>,
}
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn valid_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}
fn safe_https(s: &str) -> bool {
    Url::parse(s).is_ok_and(|u| {
        u.scheme() == "https"
            && u.host_str().is_some()
            && u.username().is_empty()
            && u.password().is_none()
            && u.port().is_none()
            && u.fragment().is_none()
    })
}
pub fn catalog() -> Result<Catalog> {
    parse_catalog(include_str!("../../../catalog/catalog-v1.json"))
}
pub fn parse_catalog(raw: &str) -> Result<Catalog> {
    if raw.len() > MAX_BODY {
        return Err(Error::Invalid);
    }
    let c: Catalog = serde_json::from_str(raw).map_err(|_| Error::Invalid)?;
    if c.schema_version != 1
        || c.entries.is_empty()
        || c.entries.len() > 2000
        || c.revision.len() > 64
    {
        return Err(Error::Invalid);
    }
    let mut ids = HashSet::new();
    let kinds = [
        "language",
        "framework",
        "library",
        "engine",
        "package_manager",
        "build_tool",
        "sdk",
        "runtime",
        "version_manager",
        "service",
        "cloud",
        "markup",
        "query_language",
        "shell",
    ];
    for e in &c.entries {
        if !valid_id(&e.id)
            || !ids.insert(e.id.as_str())
            || e.name.is_empty()
            || e.name.len() > 100
            || !kinds.contains(&e.kind.as_str())
            || !(1..=3).contains(&e.tier)
            || e.docs.as_ref().is_some_and(|u| !safe_https(u))
            || e.support
                != if e.provider.is_some() {
                    "live_metadata"
                } else {
                    "catalog_only"
                }
        {
            return Err(Error::Invalid);
        }
    }
    for e in &c.entries {
        if e.requires
            .iter()
            .any(|r| r == &e.id || !ids.contains(r.as_str()))
            || e.language
                .as_ref()
                .is_some_and(|r| !c.entries.iter().any(|x| &x.id == r && x.kind == "language"))
        {
            return Err(Error::Invalid);
        }
    }
    Ok(c)
}
pub fn verify_signed_catalog(
    raw: &[u8],
    signature: &[u8; 64],
    public_key: &[u8; 32],
) -> Result<Catalog> {
    use ed25519_dalek::{Signature, VerifyingKey};
    let key = VerifyingKey::from_bytes(public_key).map_err(|_| Error::Signature)?;
    key.verify_strict(raw, &Signature::from_bytes(signature))
        .map_err(|_| Error::Signature)?;
    parse_catalog(std::str::from_utf8(raw).map_err(|_| Error::Invalid)?)
}
pub fn allowed(p: Provider, url: &str, asset: bool) -> bool {
    if !safe_https(url) {
        return false;
    }
    let u = Url::parse(url).unwrap();
    let host = u.host_str().unwrap_or("");
    let path = u.path();
    match p {
        Provider::Node => {
            (host == "nodejs.org" && path.starts_with("/dist/"))
                || (!asset
                    && host == "raw.githubusercontent.com"
                    && path == "/nodejs/Release/main/schedule.json")
        }
        Provider::Go => {
            host == "go.dev" && path.starts_with("/dl/")
                || asset && host == "dl.google.com" && path.starts_with("/go/")
        }
        Provider::Flutter => {
            host == "storage.googleapis.com" && path.starts_with("/flutter_infra_release/releases/")
        }
        Provider::Composer => {
            host == "getcomposer.org"
                && (path == "/versions"
                    || path == "/composer.phar"
                    || path.starts_with("/download/"))
                || (!asset
                    && host == "api.github.com"
                    && path == "/repos/composer/composer/releases")
                || (asset
                    && host == "github.com"
                    && path.starts_with("/composer/composer/releases/download/"))
        }
        Provider::Dotnet => {
            host == "builds.dotnet.microsoft.com" && path.starts_with("/dotnet/")
                || asset
                    && (host == "download.visualstudio.microsoft.com"
                        || host == "download.microsoft.com")
                || asset
                    && host == "dotnetcli.blob.core.windows.net"
                    && path.starts_with("/dotnet/")
        }
        Provider::Jdk => {
            host == "api.adoptium.net" && path.starts_with("/v3/")
                || asset && host == "github.com" && path.starts_with("/adoptium/")
        }
        Provider::Python => {
            host == "www.python.org"
                && (path.starts_with("/api/v2/downloads/") || path.starts_with("/ftp/python/"))
        }
        Provider::Php => {
            host == "www.php.net"
                && (path.starts_with("/releases/") || path.starts_with("/distributions/"))
                || host == "windows.php.net" && path.starts_with("/downloads/releases/")
                || host == "downloads.php.net" && path.starts_with("/~windows/releases/")
        }
        Provider::Rust => host == "static.rust-lang.org" && path.starts_with("/dist/"),
    }
}
pub fn validate_snapshot(s: &Snapshot) -> Result<()> {
    if s.schema_version != 1
        || s.source != s.provider.source()
        || s.releases.is_empty()
        || s.releases.len() > 10000
    {
        return Err(Error::Invalid);
    }
    for r in &s.releases {
        if r.version.is_empty()
            || r.version.len() > 100
            || !r
                .version
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b".-+_ ".contains(&c))
            || r.assets.len() > 100
            || r.date.as_ref().is_some_and(|d| d.len() > 50)
            || r.eol.as_ref().is_some_and(|d| d.len() > 50)
            || r.notes.as_ref().is_some_and(|n| !safe_https(n))
        {
            return Err(Error::Invalid);
        }
        for a in &r.assets {
            if !["windows", "macos", "any"].contains(&a.os.as_str())
                || !["x64", "arm64", "x86", "any", "unknown"].contains(&a.arch.as_str())
                || !allowed(s.provider, &a.url, true)
                || a.checksum.as_ref().is_some_and(|x| {
                    !(x.len() == 64 || x.len() == 128) || !x.bytes().all(|b| b.is_ascii_hexdigit())
                })
                || a.checksum_url
                    .as_ref()
                    .is_some_and(|u| !allowed(s.provider, u, true))
                || a.signature_url
                    .as_ref()
                    .is_some_and(|u| !allowed(s.provider, u, true))
            {
                return Err(Error::Invalid);
            }
        }
    }
    Ok(())
}
pub fn channel(v: &str) -> Channel {
    let s = v.to_ascii_lowercase();
    if s.contains("alpha") {
        Channel::Alpha
    } else if s.contains("beta") {
        Channel::Beta
    } else if s.contains("rc") {
        Channel::Rc
    } else if s.contains("preview") || s.contains("pre") {
        Channel::Preview
    } else if s.contains("dev") || s.contains("nightly") {
        Channel::Dev
    } else {
        Channel::Stable
    }
}
pub fn is_stable(c: Channel) -> bool {
    matches!(c, Channel::Stable | Channel::Lts)
}
pub fn compare_versions(a: &str, b: &str) -> std::cmp::Ordering {
    fn nums(s: &str) -> Vec<u64> {
        s.split(|c: char| !c.is_ascii_digit())
            .filter_map(|x| x.parse().ok())
            .take(8)
            .collect()
    }
    let clean = |s: &str| {
        s.trim_start_matches("go")
            .trim_start_matches('v')
            .to_owned()
    };
    match (
        semver::Version::parse(&clean(a)),
        semver::Version::parse(&clean(b)),
    ) {
        (Ok(a), Ok(b)) => a.cmp(&b),
        _ => nums(a).cmp(&nums(b)).then_with(|| a.cmp(b)),
    }
}
pub fn latest(s: &Snapshot, lts: bool) -> Option<&Release> {
    s.releases
        .iter()
        .filter(|r| {
            if lts {
                r.channel == Channel::Lts
            } else {
                is_stable(r.channel)
            }
        })
        .max_by(|a, b| compare_versions(&a.version, &b.version))
}
pub struct Http {
    client: Client,
    feeds: Option<http_cache::FeedStore>,
}
impl Http {
    pub fn new() -> Result<Self> {
        Ok(Self {
            feeds: None,
            client: Client::builder()
                .user_agent("DevUnison/0.3 catalog")
                .redirect(reqwest::redirect::Policy::none())
                .timeout(Duration::from_secs(20))
                .connect_timeout(Duration::from_secs(8))
                .build()
                .map_err(|_| Error::Network)?,
        })
    }
    pub fn with_cache(path: &Path) -> Result<Self> {
        let mut http = Self::new()?;
        http.feeds = Some(http_cache::FeedStore::open(path)?);
        Ok(http)
    }
    pub fn text(&self, p: Provider, url: &str) -> Result<String> {
        if !allowed(p, url, false) {
            return Err(Error::Invalid);
        }
        if let Some(feeds) = &self.feeds {
            return feeds.fetch(&self.client, p, url);
        }
        let response = self.client.get(url).send().map_err(|_| Error::Network)?;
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
        if !response.status().is_success() {
            return Err(Error::Network);
        }
        if response
            .content_length()
            .is_some_and(|n| n > MAX_BODY as u64)
        {
            return Err(Error::Invalid);
        }
        let mut bytes = Vec::new();
        response
            .take(MAX_BODY as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| Error::Network)?;
        if bytes.len() > MAX_BODY {
            return Err(Error::Invalid);
        }
        String::from_utf8(bytes).map_err(|_| Error::Invalid)
    }
    pub fn json(&self, p: Provider, url: &str) -> Result<Value> {
        serde_json::from_str(&self.text(p, url)?).map_err(|_| Error::Invalid)
    }
}
pub trait Discovery {
    fn discover(&self, p: Provider) -> Result<Vec<Release>>;
}
impl Discovery for Http {
    fn discover(&self, p: Provider) -> Result<Vec<Release>> {
        if let Some(feeds) = &self.feeds {
            feeds.clear();
        }
        let releases = providers::discover(self, p)?;
        if let Some(feeds) = &self.feeds {
            let snapshot = Snapshot {
                schema_version: 1,
                provider: p,
                source: p.source().into(),
                fetched_at: now(),
                releases: releases.clone(),
            };
            validate_snapshot(&snapshot)?;
            if serde_json::to_vec(&snapshot)
                .map_err(|_| Error::Invalid)?
                .len()
                > MAX_BODY
            {
                return Err(Error::Invalid);
            }
            feeds.commit(p)?;
        }
        Ok(releases)
    }
}
pub struct Cache {
    db: Connection,
}
impl Cache {
    pub fn open(path: &Path) -> Result<Self> {
        let db = Connection::open(path).map_err(|_| Error::Cache)?;
        db.busy_timeout(Duration::from_secs(3))
            .map_err(|_| Error::Cache)?;
        db.execute_batch("CREATE TABLE IF NOT EXISTS provider_cache (provider TEXT PRIMARY KEY, snapshot TEXT, retry_at INTEGER NOT NULL DEFAULT 0);").map_err(|_|Error::Cache)?;
        Ok(Self { db })
    }
    fn get(&self, p: Provider) -> Result<(Option<Snapshot>, u64)> {
        let mut stmt = self
            .db
            .prepare("SELECT snapshot,retry_at FROM provider_cache WHERE provider=?1")
            .map_err(|_| Error::Cache)?;
        let mut rows = stmt.query([p.id()]).map_err(|_| Error::Cache)?;
        if let Some(r) = rows.next().map_err(|_| Error::Cache)? {
            let raw: Option<String> = r.get(0).map_err(|_| Error::Cache)?;
            let retry: i64 = r.get(1).map_err(|_| Error::Cache)?;
            let retry = u64::try_from(retry).map_err(|_| Error::Cache)?;
            let snap = raw
                .filter(|r| r.len() <= MAX_BODY)
                .and_then(|r| serde_json::from_str::<Snapshot>(&r).ok())
                .filter(|s| s.provider == p && validate_snapshot(s).is_ok());
            Ok((snap, retry))
        } else {
            Ok((None, 0))
        }
    }
    pub fn read(&self, p: Provider, t: u64) -> Result<View> {
        let (snapshot, retry) = self.get(p)?;
        let status = if retry > t {
            if snapshot.is_some() {
                "stale"
            } else {
                "unavailable"
            }
        } else if snapshot
            .as_ref()
            .is_some_and(|s| s.fetched_at <= t && t - s.fetched_at < TTL)
        {
            "fresh"
        } else if snapshot.is_some() {
            "stale"
        } else {
            "empty"
        };
        Ok(View {
            provider: p,
            status: status.into(),
            error: None,
            snapshot,
            retry_at: (retry > t).then_some(retry),
        })
    }
    pub fn refresh(
        &mut self,
        p: Provider,
        t: u64,
        force: bool,
        source: &impl Discovery,
    ) -> Result<View> {
        let prior = self.read(p, t)?;
        if prior.retry_at.is_some()
            || (!force && prior.status == "fresh")
            || prior
                .snapshot
                .as_ref()
                .is_some_and(|s| s.fetched_at <= t && t - s.fetched_at < 60)
        {
            return Ok(prior);
        }
        let result = source.discover(p).and_then(|releases| {
            let s = Snapshot {
                schema_version: 1,
                provider: p,
                source: p.source().into(),
                fetched_at: t,
                releases,
            };
            validate_snapshot(&s)?;
            Ok(s)
        });
        match result {
            Ok(s) => {
                let raw = serde_json::to_string(&s).map_err(|_| Error::Invalid)?;
                if raw.len() > MAX_BODY {
                    return Err(Error::Invalid);
                }
                self.db.execute("INSERT INTO provider_cache(provider,snapshot,retry_at) VALUES (?1,?2,0) ON CONFLICT(provider) DO UPDATE SET snapshot=excluded.snapshot,retry_at=0",params![p.id(),raw]).map_err(|_|Error::Cache)?;
                self.read(p, t)
            }
            Err(e) => {
                let retry = t.saturating_add(if matches!(e, Error::RateLimited) {
                    3600
                } else {
                    RETRY
                });
                self.db.execute("INSERT INTO provider_cache(provider,retry_at) VALUES (?1,?2) ON CONFLICT(provider) DO UPDATE SET retry_at=excluded.retry_at",params![p.id(),i64::try_from(retry).map_err(|_|Error::Cache)?]).map_err(|_|Error::Cache)?;
                Ok(View {
                    provider: p,
                    status: if prior.snapshot.is_some() {
                        "stale"
                    } else {
                        "unavailable"
                    }
                    .into(),
                    error: Some(e.to_string()),
                    snapshot: prior.snapshot,
                    retry_at: Some(retry),
                })
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::cell::Cell;
    fn release(v: &str, c: Channel) -> Release {
        Release {
            version: v.into(),
            channel: c,
            date: None,
            eol: None,
            notes: None,
            assets: vec![],
        }
    }
    fn snap(p: Provider, rs: Vec<Release>) -> Snapshot {
        Snapshot {
            schema_version: 1,
            provider: p,
            source: p.source().into(),
            fetched_at: 100,
            releases: rs,
        }
    }
    fn cache() -> Cache {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE provider_cache(provider TEXT PRIMARY KEY,snapshot TEXT,retry_at INTEGER NOT NULL DEFAULT 0)").unwrap();
        Cache { db }
    }
    struct Fake {
        calls: Cell<usize>,
        fail: bool,
        rate: bool,
    }
    impl Discovery for Fake {
        fn discover(&self, _: Provider) -> Result<Vec<Release>> {
            self.calls.set(self.calls.get() + 1);
            if self.rate {
                Err(Error::RateLimited)
            } else if self.fail {
                Err(Error::Network)
            } else {
                Ok(vec![release("v20.1.0", Channel::Stable)])
            }
        }
    }
    #[test]
    fn seed_is_valid() {
        let c = catalog().unwrap();
        assert!(c.entries.len() > 140);
        assert_eq!(
            c.entries.iter().filter(|e| e.kind == "language").count(),
            20
        );
        assert_eq!(c.entries.iter().filter(|e| e.provider.is_some()).count(), 9);
    }
    #[test]
    fn malformed_and_executable_fields_denied() {
        let raw = include_str!("../../../catalog/catalog-v1.json");
        let mut v: Value = serde_json::from_str(raw).unwrap();
        v["entries"][0]["command"] = json!("shell");
        assert!(parse_catalog(&v.to_string()).is_err());
        let mut v: Value = serde_json::from_str(raw).unwrap();
        v["schema_version"] = json!(2);
        assert!(parse_catalog(&v.to_string()).is_err());
    }
    #[test]
    fn bad_reference_and_duplicate() {
        let mut v: Value =
            serde_json::from_str(include_str!("../../../catalog/catalog-v1.json")).unwrap();
        v["entries"][0]["requires"] = json!(["missing"]);
        assert!(parse_catalog(&v.to_string()).is_err());
        v["entries"][0]["requires"] = json!([]);
        v["entries"][1]["id"] = v["entries"][0]["id"].clone();
        assert!(parse_catalog(&v.to_string()).is_err());
    }
    #[test]
    fn signature_and_tamper() {
        use ed25519_dalek::{Signer, SigningKey};
        let key = SigningKey::from_bytes(&[7; 32]);
        let raw = include_bytes!("../../../catalog/catalog-v1.json");
        let sig = key.sign(raw).to_bytes();
        assert!(verify_signed_catalog(raw, &sig, &key.verifying_key().to_bytes()).is_ok());
        let mut changed = raw.to_vec();
        changed.push(b' ');
        assert!(verify_signed_catalog(&changed, &sig, &key.verifying_key().to_bytes()).is_err());
        let wrong = SigningKey::from_bytes(&[8; 32]);
        assert!(verify_signed_catalog(raw, &sig, &wrong.verifying_key().to_bytes()).is_err());
    }
    #[test]
    fn url_policy() {
        assert!(allowed(
            Provider::Node,
            "https://nodejs.org/dist/index.json",
            false
        ));
        for u in [
            "http://nodejs.org/dist/index.json",
            "https://nodejs.org.evil.test/dist/index.json",
            "https://nodejs.org@evil.test/dist/index.json",
            "https://nodejs.org:444/dist/index.json",
            "https://nodejs.org/dist/../private",
            "https://127.0.0.1/dist/index.json",
        ] {
            assert!(!allowed(Provider::Node, u, false), "{u}");
        }
    }
    #[test]
    fn version_channels_and_order() {
        let s = snap(
            Provider::Node,
            vec![
                release("v30.0.0-alpha.1", Channel::Alpha),
                release("v20.10.0", Channel::Lts),
                release("v20.9.0", Channel::Lts),
                release("v22.1.0", Channel::Stable),
            ],
        );
        assert_eq!(latest(&s, false).unwrap().version, "v22.1.0");
        assert_eq!(latest(&s, true).unwrap().version, "v20.10.0");
        assert_eq!(channel("go1.28rc1"), Channel::Rc);
    }
    #[test]
    fn invalid_asset_checksum() {
        let mut s = snap(Provider::Node, vec![release("v20.0.0", Channel::Stable)]);
        s.releases[0].assets.push(Asset {
            os: "windows".into(),
            arch: "x64".into(),
            url: "https://nodejs.org/dist/v20.0.0/node.zip".into(),
            size: None,
            checksum: Some("bad".into()),
            checksum_url: None,
            signature_url: None,
        });
        assert!(validate_snapshot(&s).is_err());
    }
    #[test]
    fn fresh_cache_and_force_cooldown() {
        let mut c = cache();
        let f = Fake {
            calls: Cell::new(0),
            fail: false,
            rate: false,
        };
        assert_eq!(
            c.refresh(Provider::Node, 100, false, &f).unwrap().status,
            "fresh"
        );
        c.refresh(Provider::Node, 101, true, &f).unwrap();
        c.refresh(Provider::Node, 200, false, &f).unwrap();
        assert_eq!(f.calls.get(), 1);
        c.refresh(Provider::Node, 200, true, &f).unwrap();
        assert_eq!(f.calls.get(), 2);
    }
    #[test]
    fn failure_preserves_last_good_and_backoff() {
        let mut c = cache();
        let f = Fake {
            calls: Cell::new(0),
            fail: false,
            rate: false,
        };
        c.refresh(Provider::Node, 100, false, &f).unwrap();
        let bad = Fake {
            calls: Cell::new(0),
            fail: true,
            rate: false,
        };
        let r = c.refresh(Provider::Node, 100 + TTL, false, &bad).unwrap();
        assert_eq!(r.status, "stale");
        assert_eq!(r.snapshot.unwrap().fetched_at, 100);
        c.refresh(Provider::Node, 101 + TTL, true, &bad).unwrap();
        assert_eq!(bad.calls.get(), 1);
    }
    #[test]
    fn rate_limit_no_cache() {
        let mut c = cache();
        let f = Fake {
            calls: Cell::new(0),
            fail: false,
            rate: true,
        };
        let v = c.refresh(Provider::Go, 100, true, &f).unwrap();
        assert_eq!(v.retry_at, Some(3700));
        assert_eq!(v.status, "unavailable");
        c.refresh(Provider::Go, 200, true, &f).unwrap();
        assert_eq!(f.calls.get(), 1);
    }
    #[test]
    fn corrupt_cache_rejected() {
        let c = cache();
        c.db.execute("INSERT INTO provider_cache VALUES ('node','{}',0)", [])
            .unwrap();
        assert!(c.read(Provider::Node, 100).unwrap().snapshot.is_none());
    }
    #[test]
    fn node_fixture() {
        let v = json!([{"version":"v30.0.0-alpha.1","date":"2026-01-01","lts":false,"files":["win-x64-zip"]},{"version":"v20.1.0","date":"2025-01-01","lts":"test","files":["win-arm64-zip","osx-x64-tar"]}]);
        let rs = providers::node(&v, &json!({"v20":{"end":"2027-01-01"}})).unwrap();
        let s = snap(Provider::Node, rs);
        validate_snapshot(&s).unwrap();
        assert_eq!(latest(&s, true).unwrap().eol.as_deref(), Some("2027-01-01"));
        assert_eq!(s.releases[0].channel, Channel::Alpha);
    }
    #[test]
    fn go_fixture() {
        let v = json!([{"version":"go1.23.1","stable":true,"files":[{"kind":"archive","os":"windows","arch":"amd64","filename":"go1.23.1.windows-amd64.zip","sha256":"a".repeat(64),"size":42}]}]);
        let s = snap(Provider::Go, providers::go(&v).unwrap());
        validate_snapshot(&s).unwrap();
        assert_eq!(s.releases[0].assets[0].size, Some(42));
    }
    #[test]
    fn flutter_malicious_path() {
        let v = json!({"base_url":"https://storage.googleapis.com/flutter_infra_release/releases","releases":[{"version":"3.0.0","channel":"stable","archive":"stable/windows/../bad.zip"}]});
        assert!(providers::flutter(&v, "windows").is_err());
    }
    #[test]
    fn composer_fixture() {
        let v = json!({"stable":[{"version":"2.2.0","path":"/download/2.2.0/composer.phar","lts":true}]});
        let s = snap(Provider::Composer, providers::composer(&v).unwrap());
        validate_snapshot(&s).unwrap();
        assert_eq!(s.releases[0].channel, Channel::Lts);
    }
    #[test]
    fn dotnet_fixture() {
        let v = json!({"release-type":"lts","eol-date":"2028-01-01","releases":[{"release-date":"2026-01-01","sdk":{"version":"10.0.100","files":[{"rid":"win-x64","url":"https://builds.dotnet.microsoft.com/dotnet/Sdk/10.0.100/sdk.zip","hash":"a".repeat(128)}]}}]});
        let s = snap(Provider::Dotnet, providers::dotnet(&v).unwrap());
        validate_snapshot(&s).unwrap();
        assert_eq!(s.releases[0].assets[0].arch, "x64");
    }
    #[test]
    fn jdk_fixture() {
        let v = json!([{"version":{"semver":"21.0.1+9"},"binary":{"os":"windows","architecture":"x64","package":{"link":"https://github.com/adoptium/temurin21-binaries/releases/download/test/a.zip","checksum":"a".repeat(64)}}}]);
        let s = snap(Provider::Jdk, providers::jdk(&v, true).unwrap());
        validate_snapshot(&s).unwrap();
    }
    #[test]
    fn python_fixture() {
        let v = json!([{"name":"Python 3.15.0rc1","is_published":true,"pre_release":true},{"name":"Python 3.14.2","is_published":true,"pre_release":false},{"name":"Python install manager 1","is_published":true,"pre_release":false}]);
        let s = snap(Provider::Python, providers::python(&v).unwrap());
        assert_eq!(s.releases.len(), 2);
        assert_eq!(latest(&s, false).unwrap().version, "3.14.2");
    }
    #[test]
    fn php_fixture() {
        let v = json!({"8":{"version":"8.6.0","date":"1 Dec 2026"}});
        let s = snap(Provider::Php, providers::php(&v).unwrap());
        validate_snapshot(&s).unwrap();
    }
    #[test]
    fn rust_fixture() {
        let v="[pkg.rust]\nversion = '1.90.0 (test)'\n[pkg.rust.target.x86_64-pc-windows-msvc]\navailable = true\nxz_url = 'https://static.rust-lang.org/dist/rust.tar.xz'\n";
        let s = snap(Provider::Rust, providers::rust(v, Channel::Stable).unwrap());
        validate_snapshot(&s).unwrap();
    }
    #[test]
    fn legacy_go_without_digest_and_flutter_hotfix() {
        let g = json!([{"version":"go1.6beta1","stable":false,"files":[{"kind":"archive","os":"windows","arch":"amd64","filename":"go1.6beta1.windows-amd64.zip","sha256":"","size":42}]}]);
        let s = snap(Provider::Go, providers::go(&g).unwrap());
        validate_snapshot(&s).unwrap();
        assert!(s.releases[0].assets[0].checksum.is_none());
        let f = json!({"base_url":"https://storage.googleapis.com/flutter_infra_release/releases","releases":[{"version":"v1.12.13+hotfix.9","channel":"stable","archive":"stable/windows/flutter_windows_v1.12.13+hotfix.9-stable.zip"}]});
        validate_snapshot(&snap(
            Provider::Flutter,
            providers::flutter(&f, "windows").unwrap(),
        ))
        .unwrap();
    }
    #[test]
    fn dotnet_unknown_rid_is_not_assigned_an_architecture() {
        let v = json!({"releases":[{"sdk":{"version":"3.1.100","files":[{"rid":"","url":"https://download.microsoft.com/download/legacy.exe"},{"rid":"win-x64","url":"https://download.microsoft.com/download/legacy-x64.exe","hash":"a".repeat(128)}]}}]});
        let s = snap(Provider::Dotnet, providers::dotnet(&v).unwrap());
        validate_snapshot(&s).unwrap();
        assert_eq!(s.releases[0].assets.len(), 1);
    }
    #[test]
    fn malformed_rust_feed_never_panics() {
        for raw in ["", "[pkg]", "[pkg.rust]", "not toml"] {
            assert!(providers::rust(raw, Channel::Stable).is_err());
        }
    }
    #[test]
    fn disk_cache_reopen_and_offline() {
        let dir = std::env::temp_dir().join(format!(
            "devunison-catalog-test-{}-{}",
            std::process::id(),
            now()
        ));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("cache.sqlite3");
        let f = Fake {
            calls: Cell::new(0),
            fail: false,
            rate: false,
        };
        {
            let mut c = Cache::open(&path).unwrap();
            c.refresh(Provider::Node, 100, false, &f).unwrap();
        }
        {
            let c = Cache::open(&path).unwrap();
            let v = c.read(Provider::Node, 100 + TTL).unwrap();
            assert_eq!(v.status, "stale");
            assert_eq!(v.snapshot.unwrap().releases[0].version, "v20.1.0");
        }
        assert_eq!(f.calls.get(), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
