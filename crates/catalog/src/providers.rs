use super::*;
fn arr(v: &Value) -> Result<&Vec<Value>> {
    v.as_array().filter(|a| !a.is_empty()).ok_or(Error::Invalid)
}
fn st<'a>(v: &'a Value, k: &str) -> Result<&'a str> {
    v[k].as_str()
        .filter(|s| !s.is_empty())
        .ok_or(Error::Invalid)
}
fn opt(v: &Value, k: &str) -> Option<String> {
    v[k].as_str().filter(|s| !s.is_empty()).map(str::to_owned)
}
fn rel(
    v: &str,
    c: Channel,
    date: Option<String>,
    eol: Option<String>,
    notes: Option<String>,
    assets: Vec<Asset>,
) -> Release {
    Release {
        version: v.into(),
        channel: c,
        date,
        eol,
        notes,
        requirements: Default::default(),
        assets,
    }
}
fn asset(os: &str, arch: &str, url: String, checksum: Option<String>, size: Option<u64>) -> Asset {
    Asset {
        os: os.into(),
        arch: arch.into(),
        url,
        size,
        checksum,
        checksum_url: None,
        signature_url: None,
    }
}
fn arch(s: &str) -> Option<&'static str> {
    match s {
        "x64" | "amd64" | "x86_64" => Some("x64"),
        "arm64" | "aarch64" => Some("arm64"),
        "386" | "x86" | "i686" => Some("x86"),
        _ => None,
    }
}
fn os(s: &str) -> Option<&'static str> {
    match s {
        "windows" | "win" => Some("windows"),
        "darwin" | "macos" | "mac" | "osx" => Some("macos"),
        _ => None,
    }
}
fn file_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() < 256
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-_+".contains(&b))
        && !s.contains("..")
}
fn channel_release(v: &str, lts: bool) -> Channel {
    let c = channel(v);
    if lts && c == Channel::Stable {
        Channel::Lts
    } else {
        c
    }
}
pub fn node(v: &Value, schedule: &Value) -> Result<Vec<Release>> {
    let mut out = Vec::new();
    for r in arr(v)? {
        let version = st(r, "version")?;
        if !file_name(version) {
            return Err(Error::Invalid);
        }
        let lts = r["lts"].is_string();
        let files = arr(&r["files"])?;
        let mut assets = Vec::new();
        let major = version.split('.').next().ok_or(Error::Invalid)?;
        for f in files.iter().filter_map(Value::as_str) {
            let (o, a, suffix) = match f {
                "win-x64-zip" => ("windows", "x64", "win-x64.zip"),
                "win-arm64-zip" => ("windows", "arm64", "win-arm64.zip"),
                "win-x86-zip" => ("windows", "x86", "win-x86.zip"),
                "osx-x64-tar" => ("macos", "x64", "darwin-x64.tar.gz"),
                "osx-arm64-tar" => ("macos", "arm64", "darwin-arm64.tar.gz"),
                _ => continue,
            };
            let base = format!("https://nodejs.org/dist/{version}/");
            let mut a = asset(o, a, format!("{base}node-{version}-{suffix}"), None, None);
            a.checksum_url = Some(format!("{base}SHASUMS256.txt"));
            a.signature_url = Some(format!("{base}SHASUMS256.txt.sig"));
            assets.push(a);
        }
        out.push(rel(
            version,
            channel_release(version, lts),
            opt(r, "date"),
            opt(&schedule[major], "end"),
            Some(format!("https://nodejs.org/en/blog/release/{version}")),
            assets,
        ));
    }
    Ok(out)
}
pub fn go(v: &Value) -> Result<Vec<Release>> {
    let mut out = Vec::new();
    for r in arr(v)? {
        let ver = st(r, "version")?;
        let stable = r["stable"].as_bool().ok_or(Error::Invalid)?;
        let mut assets = Vec::new();
        for f in arr(&r["files"])? {
            if f["kind"] != "archive" && f["kind"] != "installer" {
                continue;
            }
            let (Some(o), Some(a)) = (os(st(f, "os")?), arch(st(f, "arch")?)) else {
                continue;
            };
            let name = st(f, "filename")?;
            if !file_name(name) {
                return Err(Error::Invalid);
            }
            assets.push(asset(
                o,
                a,
                format!("https://go.dev/dl/{name}"),
                opt(f, "sha256"),
                f["size"].as_u64(),
            ));
        }
        let c = if stable {
            Channel::Stable
        } else {
            let c = channel(ver);
            if c == Channel::Stable {
                Channel::Preview
            } else {
                c
            }
        };
        out.push(rel(ver, c, None, None, None, assets));
    }
    Ok(out)
}
pub fn flutter(v: &Value, platform: &str) -> Result<Vec<Release>> {
    if st(v, "base_url")? != "https://storage.googleapis.com/flutter_infra_release/releases" {
        return Err(Error::Invalid);
    }
    let mut out = Vec::new();
    for r in arr(&v["releases"])? {
        let ver = st(r, "version")?;
        let path = st(r, "archive")?;
        let expected = if platform == "windows" {
            "windows"
        } else {
            "macos"
        };
        if path.split('/').count() != 3
            || !path.split('/').all(file_name)
            || path.split('/').nth(1) != Some(expected)
        {
            return Err(Error::Invalid);
        }
        let c = match st(r, "channel")? {
            "stable" => Channel::Stable,
            "beta" => Channel::Beta,
            "dev" => Channel::Dev,
            _ => return Err(Error::Invalid),
        };
        let a = r["dart_sdk_arch"]
            .as_str()
            .and_then(arch)
            .unwrap_or("unknown");
        out.push(rel(
            ver,
            c,
            opt(r, "release_date"),
            None,
            None,
            vec![asset(
                platform,
                a,
                format!("https://storage.googleapis.com/flutter_infra_release/releases/{path}"),
                opt(r, "sha256"),
                None,
            )],
        ));
    }
    Ok(out)
}
pub fn composer(v: &Value) -> Result<Vec<Release>> {
    let obj = v.as_object().ok_or(Error::Invalid)?;
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for (key, rows) in obj {
        if key == "snapshot" {
            continue;
        }
        for r in arr(rows)? {
            let ver = st(r, "version")?;
            if !seen.insert(ver.to_string()) {
                continue;
            }
            let path = st(r, "path")?;
            if path != format!("/download/{ver}/composer.phar") {
                return Err(Error::Invalid);
            }
            let mut a = asset(
                "any",
                "any",
                format!("https://getcomposer.org{path}"),
                None,
                None,
            );
            a.signature_url = Some(format!("https://getcomposer.org{path}.sig"));
            out.push(rel(
                ver,
                channel_release(ver, r["lts"].as_bool().unwrap_or(false)),
                None,
                opt(r, "maintenance-until"),
                None,
                vec![a],
            ));
        }
    }
    Ok(out)
}
pub fn dotnet(v: &Value) -> Result<Vec<Release>> {
    let mut out = Vec::new();
    let lts = v["release-type"] == "lts";
    let eol = opt(v, "eol-date");
    for r in arr(&v["releases"])? {
        let sdks = if let Some(a) = r["sdks"].as_array() {
            a.clone()
        } else if r["sdk"].is_object() {
            vec![r["sdk"].clone()]
        } else {
            continue;
        };
        for sdk in sdks {
            let ver = st(&sdk, "version")?;
            let mut assets = Vec::new();
            for f in arr(&sdk["files"])? {
                let Some(rid) = f["rid"].as_str().filter(|r| !r.is_empty()) else {
                    continue;
                };
                let Some((o, a)) = rid.split_once('-') else {
                    continue;
                };
                let (Some(o), Some(a)) = (os(o), arch(a)) else {
                    continue;
                };
                let url = st(f, "url")?;
                if !allowed(Provider::Dotnet, url, true) {
                    return Err(Error::Invalid);
                }
                assets.push(asset(o, a, url.into(), opt(f, "hash"), None));
            }
            out.push(rel(
                ver,
                channel_release(ver, lts),
                opt(r, "release-date"),
                eol.clone(),
                opt(r, "release-notes"),
                assets,
            ));
        }
    }
    Ok(out)
}
pub fn jdk(v: &Value, lts: bool) -> Result<Vec<Release>> {
    let mut out = Vec::new();
    for r in arr(v)? {
        let ver = st(&r["version"], "semver")?;
        let b = &r["binary"];
        let (Some(o), Some(a)) = (os(st(b, "os")?), arch(st(b, "architecture")?)) else {
            continue;
        };
        let p = &b["package"];
        let mut ar = asset(
            o,
            a,
            st(p, "link")?.into(),
            opt(p, "checksum"),
            p["size"].as_u64(),
        );
        ar.checksum_url = opt(p, "checksum_link");
        ar.signature_url = opt(p, "signature_link");
        out.push(rel(
            ver,
            channel_release(ver, lts),
            opt(r, "timestamp"),
            None,
            opt(r, "release_link"),
            vec![ar],
        ));
    }
    Ok(out)
}
pub fn python(v: &Value) -> Result<Vec<Release>> {
    let mut out = Vec::new();
    for r in arr(v)? {
        let name = st(r, "name")?;
        let Some(ver) = name.strip_prefix("Python ") else {
            continue;
        };
        if !ver.as_bytes().first().is_some_and(u8::is_ascii_digit) || r["is_published"] != true {
            continue;
        }
        let pre = r["pre_release"].as_bool().ok_or(Error::Invalid)?;
        let c = if pre {
            if ver.contains('a') {
                Channel::Alpha
            } else if ver.contains('b') {
                Channel::Beta
            } else if ver.contains("rc") {
                Channel::Rc
            } else {
                Channel::Preview
            }
        } else {
            Channel::Stable
        };
        out.push(rel(
            ver,
            c,
            opt(r, "release_date"),
            None,
            opt(r, "release_notes_url").filter(|u| safe_https(u)),
            vec![],
        ));
    }
    Ok(out)
}
pub fn php(v: &Value) -> Result<Vec<Release>> {
    let mut out = Vec::new();
    for r in v.as_object().ok_or(Error::Invalid)?.values() {
        let ver = st(r, "version")?;
        if semver::Version::parse(ver).is_err() {
            continue;
        }
        let notes = r["announcement"]["English"]
            .as_str()
            .filter(|u| u.starts_with("/releases/"))
            .map(|u| format!("https://www.php.net{u}"));
        out.push(rel(ver, channel(ver), opt(r, "date"), None, notes, vec![]));
    }
    Ok(out)
}
pub fn rust(raw: &str, c: Channel) -> Result<Vec<Release>> {
    let v: toml::Value = toml::from_str(raw).map_err(|_| Error::Invalid)?;
    let p = v
        .get("pkg")
        .and_then(|x| x.get("rust"))
        .ok_or(Error::Invalid)?;
    let ver = p
        .get("version")
        .ok_or(Error::Invalid)?
        .as_str()
        .ok_or(Error::Invalid)?
        .split_whitespace()
        .next()
        .ok_or(Error::Invalid)?;
    let date = v
        .get("date")
        .and_then(toml::Value::as_str)
        .map(str::to_owned);
    let mut assets = Vec::new();
    for (target, o, a) in [
        ("x86_64-pc-windows-msvc", "windows", "x64"),
        ("aarch64-pc-windows-msvc", "windows", "arm64"),
        ("x86_64-apple-darwin", "macos", "x64"),
        ("aarch64-apple-darwin", "macos", "arm64"),
    ] {
        if let Some(t) = p.get("target").and_then(|t| t.get(target)) {
            if t.get("available").and_then(toml::Value::as_bool) != Some(true) {
                continue;
            }
            if let Some(url) = t.get("xz_url").and_then(toml::Value::as_str) {
                assets.push(asset(
                    o,
                    a,
                    url.into(),
                    t.get("xz_hash")
                        .and_then(toml::Value::as_str)
                        .map(str::to_owned),
                    None,
                ));
            }
        }
    }
    Ok(vec![rel(ver, c, date, None, None, assets)])
}
pub fn discover(h: &Http, p: Provider) -> Result<Vec<Release>> {
    let mut releases = match p {
        Provider::Node => node(
            &h.json(p, p.source())?,
            &h.json(
                p,
                "https://raw.githubusercontent.com/nodejs/Release/main/schedule.json",
            )?,
        )?,
        Provider::Go => go(&h.json(p, p.source())?)?,
        Provider::Flutter => {
            let mut w = flutter(&h.json(p, p.source())?, "windows")?;
            w.extend(flutter(&h.json(p,"https://storage.googleapis.com/flutter_infra_release/releases/releases_macos.json")?,"macos")?);
            w
        }
        Provider::Composer => {
            let mut out = composer(&h.json(p, p.source())?)?;
            // The current official Composer feed remains usable if optional GitHub history is rate limited.
            match h.json(
                p,
                "https://api.github.com/repos/composer/composer/releases?per_page=100",
            ) {
                Ok(history) => out.extend(composer_history(&history, &out)?),
                Err(Error::RateLimited | Error::Network) => {}
                Err(e) => return Err(e),
            }
            out
        }
        Provider::Dotnet => {
            let index = h.json(p, p.source())?;
            let rows = arr(&index["releases-index"])?;
            if rows.len() > 24 {
                return Err(Error::Invalid);
            }
            let mut out = Vec::new();
            for r in rows {
                out.extend(dotnet(&h.json(p, st(r, "releases.json")?)?)?)
            }
            out
        }
        Provider::Jdk => {
            let index = h.json(p, p.source())?;
            let lts = arr(&index["available_lts_releases"])?;
            let mut majors: Vec<u64> = lts.iter().filter_map(Value::as_u64).collect();
            majors.push(
                index["most_recent_feature_release"]
                    .as_u64()
                    .ok_or(Error::Invalid)?,
            );
            majors.sort_unstable();
            majors.dedup();
            if majors.len() > 12 {
                return Err(Error::Invalid);
            }
            let mut out = Vec::new();
            for major in majors {
                let url=format!("https://api.adoptium.net/v3/assets/feature_releases/{major}/ga?architecture=x64&image_type=jdk&os=windows&page_size=20&page=0");
                out.extend(jdk_history(
                    &h.json(p, &url)?,
                    lts.iter().any(|n| n.as_u64() == Some(major)),
                )?);
            }
            out
        }
        Provider::Python => python_assets(
            &h.json(p, p.source())?,
            &h.json(p, "https://www.python.org/api/v2/downloads/release_file/")?,
        )?,
        Provider::Php => {
            let mut out = php(&h.json(p, p.source())?)?;
            for major in [7, 8] {
                out.extend(php_history(&h.json(
                    p,
                    &format!("https://www.php.net/releases/index.php?json&version={major}&max=100"),
                )?)?);
            }
            out.extend(php_windows(&h.json(
                p,
                "https://downloads.php.net/~windows/releases/releases.json",
            )?)?);
            out
        }
        Provider::Rust => {
            let mut out = rust(&h.text(p, p.source())?, Channel::Stable)?;
            out.extend(rust(
                &h.text(
                    p,
                    "https://static.rust-lang.org/dist/channel-rust-beta.toml",
                )?,
                Channel::Beta,
            )?);
            out
        }
        _ => super::registry::discover(h, p)?,
    };
    // Merge same channel/version across platform-specific feeds and SDK feature bands.
    let mut merged: Vec<Release> = Vec::new();
    for r in releases.drain(..) {
        if let Some(old) = merged
            .iter_mut()
            .find(|x| x.version == r.version && x.channel == r.channel)
        {
            if old.date.is_none() {
                old.date = r.date;
            }
            if old.eol.is_none() {
                old.eol = r.eol;
            }
            if old.requirements.is_empty() {
                old.requirements = r.requirements;
            }
            if old.notes.is_none() {
                old.notes = r.notes;
            }
            for a in r.assets {
                if !old.assets.iter().any(|x| x.url == a.url) {
                    old.assets.push(a)
                }
            }
        } else {
            merged.push(r)
        }
    }
    merged.sort_by(|a, b| super::registry::compare(p, &b.version, &a.version));
    Ok(merged)
}

// Official supplemental feeds: preserve the primary release metadata and attach only
// positively identified platform assets. Unknown architecture stays unknown.
pub fn python_assets(rows: &Value, files: &Value) -> Result<Vec<Release>> {
    let mut out = python(rows)?;
    let mut ids = std::collections::HashMap::new();
    for r in arr(rows)? {
        if let Some(v) = r["name"].as_str().and_then(|s| s.strip_prefix("Python ")) {
            if let Some(id) = r["resource_uri"].as_str() {
                ids.insert(id, v);
            }
        }
    }
    for f in arr(files)? {
        if f["is_source"] != false {
            continue;
        }
        let Some(ver) = f["release"].as_str().and_then(|u| ids.get(u)) else {
            continue;
        };
        let name = st(f, "name")?.to_ascii_lowercase();
        let o = match f["os"].as_str() {
            Some("https://www.python.org/api/v2/downloads/os/1/") => "windows",
            Some("https://www.python.org/api/v2/downloads/os/2/") => "macos",
            _ => continue,
        };
        let a = if name.contains("universal2") {
            "any"
        } else if name.contains("arm64") || name.contains("arm 64") {
            "arm64"
        } else if name.contains("64-bit") && !name.contains("32-bit") && o == "windows"
            || name.contains("intel-only")
        {
            "x64"
        } else if name.contains("32-bit") && !name.contains("64-bit") && o == "windows" {
            "x86"
        } else {
            "unknown"
        };
        let url = st(f, "url")?;
        if !allowed(Provider::Python, url, true) {
            continue;
        }
        let mut ar = asset(
            o,
            a,
            url.into(),
            opt(f, "sha256_sum"),
            f["filesize"].as_u64(),
        );
        ar.signature_url = opt(f, "sigstore_bundle_file")
            .or_else(|| opt(f, "gpg_signature_file"))
            .filter(|u| allowed(Provider::Python, u, true));
        if let Some(r) = out.iter_mut().find(|r| r.version == *ver) {
            if !r.assets.iter().any(|x| x.url == ar.url) {
                r.assets.push(ar)
            }
        }
    }
    Ok(out)
}
pub fn php_history(rows: &Value) -> Result<Vec<Release>> {
    let mut out = Vec::new();
    for (ver, r) in rows.as_object().ok_or(Error::Invalid)? {
        if semver::Version::parse(ver).is_err() {
            continue;
        }
        let notes = r["announcement"]["English"]
            .as_str()
            .filter(|u| u.starts_with("/releases/"))
            .map(|u| format!("https://www.php.net{u}"));
        out.push(rel(ver, channel(ver), opt(r, "date"), None, notes, vec![]));
    }
    Ok(out)
}
pub fn php_windows(rows: &Value) -> Result<Vec<Release>> {
    let mut out = Vec::new();
    for (_, r) in rows.as_object().ok_or(Error::Invalid)? {
        let ver = st(r, "version")?;
        let mut assets = Vec::new();
        for (k, v) in r.as_object().ok_or(Error::Invalid)? {
            if !(k.starts_with("ts-") || k.starts_with("nts-")) {
                continue;
            }
            let Some(a) = k.rsplit('-').next().and_then(arch) else {
                continue;
            };
            let zip = &v["zip"];
            let path = st(zip, "path")?;
            if !file_name(path) || !path.ends_with(".zip") {
                return Err(Error::Invalid);
            }
            assets.push(asset(
                "windows",
                a,
                format!("https://downloads.php.net/~windows/releases/{path}"),
                opt(zip, "sha256"),
                None,
            ));
        }
        out.push(rel(ver, channel(ver), None, None, None, assets));
    }
    Ok(out)
}
pub fn composer_history(rows: &Value, current: &[Release]) -> Result<Vec<Release>> {
    let mut out = Vec::new();
    for r in arr(rows)? {
        if r["draft"] == true {
            continue;
        }
        let ver = st(r, "tag_name")?;
        if semver::Version::parse(ver).is_err() {
            continue;
        }
        let c = current
            .iter()
            .find(|x| x.version == ver)
            .map(|x| x.channel)
            .unwrap_or_else(|| {
                let c = channel(ver);
                if r["prerelease"] == true && c == Channel::Stable {
                    Channel::Preview
                } else {
                    c
                }
            });
        let mut assets = Vec::new();
        if let Some(files) = r["assets"].as_array() {
            for f in files {
                if f["name"] != "composer.phar" {
                    continue;
                }
                let url = st(f, "browser_download_url")?;
                let mut a = asset(
                    "any",
                    "any",
                    url.into(),
                    f["digest"]
                        .as_str()
                        .and_then(|d| d.strip_prefix("sha256:"))
                        .map(str::to_owned),
                    f["size"].as_u64(),
                );
                a.signature_url = files
                    .iter()
                    .find(|x| x["name"] == "composer.phar.asc")
                    .and_then(|x| opt(x, "browser_download_url"));
                assets.push(a);
            }
        }
        out.push(rel(
            ver,
            c,
            opt(r, "published_at"),
            None,
            opt(r, "html_url"),
            assets,
        ));
    }
    Ok(out)
}
pub fn jdk_history(rows: &Value, lts: bool) -> Result<Vec<Release>> {
    let mut out = Vec::new();
    for r in arr(rows)? {
        let ver = st(&r["version_data"], "semver")?;
        let mut assets = Vec::new();
        for b in arr(&r["binaries"])? {
            let (Some(o), Some(a)) = (os(st(b, "os")?), arch(st(b, "architecture")?)) else {
                continue;
            };
            for key in ["package", "installer"] {
                let p = &b[key];
                if !p.is_object() {
                    continue;
                }
                let mut ar = asset(
                    o,
                    a,
                    st(p, "link")?.into(),
                    opt(p, "checksum"),
                    p["size"].as_u64(),
                );
                ar.checksum_url = opt(p, "checksum_link");
                ar.signature_url = opt(p, "signature_link");
                assets.push(ar);
            }
        }
        out.push(rel(
            ver,
            channel_release(ver, lts),
            opt(r, "timestamp"),
            None,
            opt(r, "release_link"),
            assets,
        ));
    }
    Ok(out)
}
