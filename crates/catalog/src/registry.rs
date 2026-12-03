//! Version-only registry feeds. A package record is not an installable platform binary.
use super::*;
use std::collections::{BTreeMap, BTreeSet};
fn safe_version(v: &str) -> bool {
    !v.is_empty()
        && v.len() <= 100
        && v.as_bytes()[0].is_ascii_digit()
        && v.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-+_!".contains(&b))
}
fn date(v: Option<&Value>) -> Option<String> {
    v.and_then(Value::as_str)
        .filter(|s| {
            s.len() >= 10
                && s.len() <= 50
                && s.bytes()
                    .all(|b| b.is_ascii_digit() || b"-:T.Z+".contains(&b))
        })
        .map(str::to_owned)
}
fn req(v: &Value) -> BTreeMap<String, String> {
    let mut result = BTreeMap::new();
    if let Some(m) = v.as_object() {
        for (k, x) in m.iter().take(40) {
            if let Some(x) = x.as_str().filter(|s| {
                s.len() <= 200
                    && !s.chars().any(char::is_control)
                    && !s.contains("://")
                    && !s.contains('@')
            }) {
                if k.len() <= 100
                    && k.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"-_./".contains(&b))
                {
                    result.insert(k.to_owned(), x.to_owned());
                }
            }
        }
    }
    result
}
fn release(
    v: &str,
    c: Channel,
    d: Option<String>,
    requirements: BTreeMap<String, String>,
) -> Release {
    Release {
        version: v.to_owned(),
        channel: c,
        date: d,
        eol: None,
        notes: None,
        requirements,
        assets: vec![],
    }
}
fn semver_channel(v: &str) -> Option<Channel> {
    let parsed = semver::Version::parse(v.trim_start_matches('v')).ok()?;
    Some(if parsed.pre.is_empty() {
        Channel::Stable
    } else {
        let c = channel(parsed.pre.as_str());
        if c == Channel::Stable {
            Channel::Preview
        } else {
            c
        }
    })
}
fn npm(v: &Value, name: &str) -> Result<Vec<Release>> {
    if v["name"].as_str() != Some(name) {
        return Err(Error::Invalid);
    }
    let versions = v["versions"].as_object().ok_or(Error::Invalid)?;
    let mut out = Vec::new();
    for (k, r) in versions {
        if !safe_version(k)
            || r["version"].as_str() != Some(k)
            || r["name"].as_str().is_some_and(|n| n != name)
            || r["deprecated"].as_str().is_some_and(|s| !s.is_empty())
        {
            continue;
        }
        let Some(c) = semver_channel(k) else { continue };
        out.push(release(k, c, date(v["time"].get(k)), req(&r["engines"])));
    }
    Ok(out)
}
fn python(v: &Value, name: &str) -> Result<Vec<Release>> {
    let norm = |s: &str| s.to_ascii_lowercase().replace(['_', '.'], "-");
    if v["info"]["name"]
        .as_str()
        .is_none_or(|n| norm(n) != norm(name))
    {
        return Err(Error::Invalid);
    }
    let rows = v["releases"].as_object().ok_or(Error::Invalid)?;
    let mut out = Vec::new();
    for (k, files) in rows {
        if !safe_version(k) {
            continue;
        }
        let Ok(parsed) = k.parse::<pep440_rs::Version>() else {
            continue;
        };
        let Some(files) = files.as_array() else {
            continue;
        };
        let files: Vec<_> = files.iter().filter(|f| f["yanked"] == false).collect();
        if files.is_empty() {
            continue;
        }
        let mut ranges = BTreeSet::new();
        for f in &files {
            if let Some(v) = f["requires_python"]
                .as_str()
                .filter(|s| s.len() <= 200 && !s.chars().any(char::is_control))
            {
                ranges.insert(v);
            }
        }
        let requirements = if ranges.len() == 1
            && files
                .iter()
                .all(|f| f["requires_python"].as_str().is_some())
        {
            BTreeMap::from([(
                "python".into(),
                ranges.into_iter().next().unwrap().to_owned(),
            )])
        } else {
            BTreeMap::new()
        };
        let d = files
            .iter()
            .filter_map(|f| date(f.get("upload_time_iso_8601")))
            .min();
        let c = if parsed.is_dev() {
            Channel::Dev
        } else if parsed.is_pre() {
            Channel::Preview
        } else {
            Channel::Stable
        };
        out.push(release(k, c, d, requirements));
    }
    Ok(out)
}
fn packagist(v: &Value, name: &str) -> Result<Vec<Release>> {
    let rows = v["packages"][name].as_array().ok_or(Error::Invalid)?;
    let minified = v["minified"].as_str();
    if minified.is_some_and(|x| x != "composer/2.0") {
        return Err(Error::Invalid);
    }
    let mut prior = serde_json::Map::new();
    let mut out = Vec::new();
    for row in rows {
        let m = row.as_object().ok_or(Error::Invalid)?;
        if minified.is_none() {
            prior.clear()
        }
        if let Some(unset) = m.get("__unset") {
            for k in unset.as_array().ok_or(Error::Invalid)? {
                prior.remove(k.as_str().ok_or(Error::Invalid)?);
            }
        }
        for (k, x) in m {
            if k != "__unset" {
                prior.insert(k.clone(), x.clone());
            }
        }
        let Some(ver) = prior.get("version").and_then(Value::as_str) else {
            continue;
        };
        let ver = ver.trim_start_matches('v');
        if !safe_version(ver) {
            continue;
        }
        let Some(c) = semver_channel(ver) else {
            continue;
        };
        if prior
            .get("name")
            .and_then(Value::as_str)
            .is_some_and(|n| n != name)
        {
            return Err(Error::Invalid);
        }
        let requirements = prior
            .get("require")
            .map(req)
            .unwrap_or_default()
            .into_iter()
            .filter(|(k, _)| {
                k == "php"
                    || k.starts_with("ext-")
                    || k == "composer-runtime-api"
                    || k == "composer-plugin-api"
            })
            .collect();
        out.push(release(ver, c, date(prior.get("time")), requirements));
    }
    Ok(out)
}
fn crates(v: &Value) -> Result<Vec<Release>> {
    let rows = v["versions"].as_array().ok_or(Error::Invalid)?;
    let mut out = Vec::new();
    for r in rows {
        if r["yanked"] != false {
            continue;
        }
        let Some(ver) = r["num"].as_str().filter(|s| safe_version(s)) else {
            continue;
        };
        let Some(c) = semver_channel(ver) else {
            continue;
        };
        let mut requirements = BTreeMap::new();
        if let Some(v) = r["rust_version"].as_str().filter(|s| safe_version(s)) {
            requirements.insert("rust".into(), v.to_owned());
        }
        out.push(release(ver, c, date(r.get("created_at")), requirements));
    }
    Ok(out)
}
fn gems(v: &Value) -> Result<Vec<Release>> {
    let mut out = Vec::new();
    for r in v.as_array().ok_or(Error::Invalid)? {
        let Some(ver) = r["number"].as_str().filter(|s| safe_version(s)) else {
            continue;
        };
        // Platform-specific gem variants are not merged into generic runtime requirements.
        if r["platform"] != "ruby" {
            continue;
        }
        let c = match r["prerelease"].as_bool() {
            Some(true) => Channel::Preview,
            Some(false) => Channel::Stable,
            None => continue,
        };
        let mut requirements = BTreeMap::new();
        if let Some(x) = r["ruby_version"]
            .as_str()
            .filter(|s| s.len() <= 200 && !s.chars().any(char::is_control))
        {
            requirements.insert("ruby".into(), x.to_owned());
        }
        out.push(release(ver, c, date(r.get("built_at")), requirements));
    }
    Ok(out)
}
fn github(v: &Value, name: &str) -> Result<Vec<Release>> {
    let mut out = Vec::new();
    for r in v.as_array().ok_or(Error::Invalid)? {
        if r["draft"] != false {
            continue;
        }
        let Some(tag) = r["tag_name"].as_str() else {
            continue;
        };
        let Some(ver) = tag_version(name, tag) else {
            continue;
        };
        let ver = ver.as_str();
        if !safe_version(ver) {
            continue;
        }
        let c = if r["prerelease"] == true {
            Channel::Preview
        } else if r["prerelease"] == false {
            if name == "godotengine/godot" && ver.ends_with("-stable") {
                Channel::Stable
            } else if let Some(c) = semver_channel(ver) {
                c
            } else if ver
                .split('.')
                .all(|x| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit()))
            {
                Channel::Stable
            } else {
                continue;
            }
        } else {
            continue;
        };
        out.push(release(
            ver,
            c,
            date(r.get("published_at")),
            BTreeMap::new(),
        ));
    }
    Ok(out)
}

fn registry_version(v: &str) -> Option<Channel> {
    if let Some(c) = semver_channel(v) {
        return Some(c);
    }
    let (base, suffix) = v.split_once(['-', '+']).unwrap_or((v, ""));
    let base = base
        .trim_end_matches(".Final")
        .trim_end_matches(".RELEASE")
        .trim_end_matches(".GA");
    if !base
        .split('.')
        .all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
    {
        return None;
    }
    if suffix.is_empty() {
        Some(Channel::Stable)
    } else {
        Some(Channel::Preview)
    }
}
fn tag_version(name: &str, tag: &str) -> Option<String> {
    let v = match name {
        "oven-sh/bun" => tag.strip_prefix("bun-v")?,
        "libsdl-org/SDL" | "nginx/nginx" => tag.strip_prefix("release-")?,
        "erlang/otp" => tag.strip_prefix("OTP-")?,
        "sqlite/sqlite" => tag.strip_prefix("version-")?,
        "MariaDB/server" => tag.strip_prefix("mariadb-")?,
        "apache/httpd" => tag.trim_start_matches("httpd-").trim_start_matches('v'),
        "postgres/postgres" => {
            return tag
                .strip_prefix("REL_")
                .map(|v| v.replace('_', "."))
                .filter(|v| {
                    v.split('.')
                        .all(|x| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit()))
                        && v.contains('.')
                })
        }
        _ => tag.trim_start_matches('v'),
    };
    safe_version(v).then(|| v.to_owned())
}
fn tag_rows(v: &Value, name: &str) -> Result<Vec<Release>> {
    let mut out = vec![];
    for r in v.as_array().ok_or(Error::Invalid)? {
        let Some(ver) = r["name"].as_str().and_then(|s| tag_version(name, s)) else {
            continue;
        };
        let Some(c) = registry_version(&ver) else {
            continue;
        };
        out.push(release(&ver, c, None, BTreeMap::new()));
    }
    Ok(out)
}
fn text_rows(p: Provider, body: &str) -> Result<Vec<Release>> {
    let (kind, _) = p.registry().ok_or(Error::Invalid)?;
    let versions: Vec<String> = match kind {
        "go" => body
            .lines()
            .take(12000)
            .filter_map(|v| v.strip_prefix('v'))
            .map(str::to_owned)
            .collect(),
        "maven" => {
            use quick_xml::{events::Event, Reader};
            let mut r = Reader::from_str(body);
            r.config_mut().trim_text(true);
            let mut path = Vec::<String>::new();
            let mut out = vec![];
            let mut eof = false;
            for _ in 0..100000 {
                match r.read_event().map_err(|_| Error::Invalid)? {
                    Event::Start(e) => {
                        if path.len() > 12 {
                            return Err(Error::Invalid);
                        }
                        path.push(e.local_name().as_ref().to_owned());
                    }
                    Event::End(_) => {
                        path.pop().ok_or(Error::Invalid)?;
                    }
                    Event::Text(t) => {
                        if path == ["metadata", "versioning", "versions", "version"] {
                            out.push(t.as_ref().to_owned());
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
            if !eof || !path.is_empty() {
                return Err(Error::Invalid);
            }
            out
        }
        _ => return Err(Error::Invalid),
    };
    let out = versions
        .into_iter()
        .filter(|v| safe_version(v))
        .filter_map(|v| registry_version(&v).map(|c| release(&v, c, None, BTreeMap::new())))
        .collect();
    normalize(p, out)
}
fn nuget(v: &Value) -> Result<Vec<Release>> {
    Ok(v["versions"]
        .as_array()
        .ok_or(Error::Invalid)?
        .iter()
        .filter_map(Value::as_str)
        .filter(|v| safe_version(v))
        .filter_map(|v| registry_version(v).map(|c| release(v, c, None, BTreeMap::new())))
        .collect())
}
fn hex(v: &Value, name: &str) -> Result<Vec<Release>> {
    if v["name"].as_str() != Some(name) {
        return Err(Error::Invalid);
    }
    Ok(v["releases"]
        .as_array()
        .ok_or(Error::Invalid)?
        .iter()
        .filter(|r| r["retirement"].is_null())
        .filter_map(|r| {
            let ver = r["version"].as_str()?;
            if !safe_version(ver) {
                return None;
            }
            Some(release(
                ver,
                semver_channel(ver)?,
                date(r.get("inserted_at")),
                BTreeMap::new(),
            ))
        })
        .collect())
}
fn npm_latest(v: &Value, name: &str) -> Result<Vec<Release>> {
    if v["name"].as_str() != Some(name) {
        return Err(Error::Invalid);
    }
    let ver = v["version"]
        .as_str()
        .filter(|v| safe_version(v))
        .ok_or(Error::Invalid)?;
    if v["deprecated"].as_str().is_some_and(|s| !s.is_empty()) {
        return Err(Error::Invalid);
    }
    Ok(vec![release(
        ver,
        semver_channel(ver).ok_or(Error::Invalid)?,
        None,
        req(&v["engines"]),
    )])
}

pub(crate) fn compare(p: Provider, a: &str, b: &str) -> std::cmp::Ordering {
    if p.registry().is_some_and(|(k, _)| k == "pypi") {
        if let (Ok(a), Ok(b)) = (
            a.parse::<pep440_rs::Version>(),
            b.parse::<pep440_rs::Version>(),
        ) {
            return a.cmp(&b);
        }
    }
    compare_versions(a, b)
}
pub(crate) fn parse(p: Provider, v: &Value) -> Result<Vec<Release>> {
    let (kind, name) = p.registry().ok_or(Error::Invalid)?;
    let rows = match kind {
        "npm" => npm(v, name),
        "npm_latest" => npm_latest(v, name),
        "github_tags" => tag_rows(v, name),
        "nuget" => nuget(v),
        "hex" => hex(v, name),
        "pypi" => python(v, name),
        "packagist" => packagist(v, name),
        "crates" => crates(v),
        "rubygems" => gems(v),
        "github" => github(v, name),
        _ => Err(Error::Invalid),
    }?;
    normalize(p, rows)
}
fn normalize(p: Provider, mut rows: Vec<Release>) -> Result<Vec<Release>> {
    rows.sort_by(|a, b| compare(p, &b.version, &a.version));
    // Preserve stable and preview choices separately so a flood of nightly releases cannot hide stable releases.
    let mut seen = HashSet::new();
    let (mut stable, mut preview) = (0, 0);
    rows.retain(|r| {
        if !seen.insert(r.version.clone()) {
            return false;
        }
        if is_stable(r.channel) {
            stable += 1;
            stable <= 1000
        } else {
            preview += 1;
            preview <= 200
        }
    });
    if rows.is_empty() {
        return Err(Error::Invalid);
    }
    Ok(rows)
}
pub(crate) fn discover(h: &Http, p: Provider) -> Result<Vec<Release>> {
    if p.registry()
        .is_some_and(|(k, _)| matches!(k, "maven" | "go"))
    {
        text_rows(p, &h.text(p, p.source())?)
    } else {
        parse(p, &h.json(p, p.source())?)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn npm_identity_prerelease_and_deprecation() {
        let v = json!({"name":"react","versions":{"19.0.0":{"version":"19.0.0","engines":{"node":">=18"}},"20.0.0-canary.1":{"version":"20.0.0-canary.1"},"99.0.0":{"version":"99.0.0","deprecated":"unsafe"},"100.0.0":{"version":"100.0.0","name":"wrong"}}});
        let rows = parse(Provider::MetaReact, &v).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].channel, Channel::Preview);
        assert_eq!(rows[1].requirements["node"], ">=18");
        assert!(rows[1].assets.is_empty());
        assert!(parse(Provider::MetaVue, &v).is_err());
    }
    #[test]
    fn python_yanked_and_pep440() {
        let v = json!({"info":{"name":"Django"},"releases":{"5.0.0":[{"yanked":false,"requires_python":">=3.10"}],"6.0rc1":[{"yanked":false}],"99.0":[{"yanked":true}],"5.0.0.post1":[{"yanked":false}]}});
        let rows = parse(Provider::MetaDjango, &v).unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].channel, Channel::Preview);
        assert_eq!(rows[1].version, "5.0.0.post1");
    }
    #[test]
    fn packagist_expands_fields_and_unset() {
        let v = json!({"minified":"composer/2.0","packages":{"laravel/framework":[{"name":"laravel/framework","version":"v12.1.0","require":{"php":"^8.2","other/pkg":"^1"}},{"version":"v12.0.0"},{"version":"v11.0.0","__unset":["require"]}]}});
        let rows = parse(Provider::MetaLaravel, &v).unwrap();
        assert_eq!(rows[0].requirements.len(), 1);
        assert_eq!(rows[1].requirements["php"], "^8.2");
        assert!(rows[2].requirements.is_empty());
    }
    #[test]
    fn crate_and_github_filter_invalid_releases() {
        let v = json!({"versions":[{"num":"0.9.0","yanked":false,"rust_version":"1.80"},{"num":"9.0.0","yanked":true}]});
        assert_eq!(parse(Provider::MetaAxum, &v).unwrap().len(), 1);
        let v = json!([{"draft":false,"prerelease":false,"tag_name":"4.5-stable"},{"draft":true,"prerelease":false,"tag_name":"99.0.0"},{"draft":false,"prerelease":true,"tag_name":"5.0-beta1"}]);
        let rows = parse(Provider::MetaGodot, &v).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(
            rows.iter()
                .find(|r| r.version == "4.5-stable")
                .unwrap()
                .channel,
            Channel::Stable
        );
    }
    #[test]
    fn registry_source_is_exact_and_metadata_only() {
        for p in Provider::ALL.into_iter().filter(|p| p.registry().is_some()) {
            assert!(allowed(p, p.source(), false));
            assert!(!allowed(p, p.source(), true));
            assert!(!allowed(p, &format!("{}&extra=1", p.source()), false));
        }
    }

    #[test]
    fn registry_special_tags_and_maven_xml() {
        assert_eq!(
            tag_version("oven-sh/bun", "bun-v1.4.5").as_deref(),
            Some("1.4.5")
        );
        assert_eq!(
            tag_version("postgres/postgres", "REL_18_1").as_deref(),
            Some("18.1")
        );
        assert!(tag_version("postgres/postgres", "REL_18_BETA1").is_none());
        let body="<metadata><versioning><versions><version>3.1.0</version><version>4.0.0-M1</version></versions></versioning></metadata>";
        let r = text_rows(Provider::MetaSpringBoot, body).unwrap();
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].channel, Channel::Preview);
        assert!(text_rows(Provider::MetaSpringBoot, "<!DOCTYPE metadata><metadata/>").is_err());
        assert_eq!(
            parse(
                Provider::MetaAvalonia,
                &json!({"versions":["11.0.0","12.0.0-preview1"]})
            )
            .unwrap()
            .len(),
            2
        );
        assert_eq!(
            text_rows(Provider::MetaGin, "v1.1.0\nv1.2.0\n").unwrap()[0].version,
            "1.2.0"
        );
    }
}
