// Bounded static extractors for formats with native resolution semantics.
use crate::model::*;
use serde_json::Value as V;
use Ecosystem::*;
use Kind::*;
fn entry(a: &mut Analysis, m: &str, p: &str, e: Ecosystem, n: &str, v: &str, deps: Vec<String>) {
    if n.is_empty() || v.is_empty() {
        return;
    }
    let i = a.locked.len();
    add_locked(
        a,
        Locked {
            module: m.into(),
            ecosystem: e,
            name: n.into(),
            version: v.into(),
            locator: format!("entry-{i}"),
            source: p.into(),
            dependencies: deps,
        },
    )
}
fn need(a: &mut Analysis, m: &str, p: &str, e: Ecosystem, k: Kind, n: &str, v: &str) {
    add_req(a, m, e, k, n, v, p, true)
}
fn coordinate(s: &str) -> Option<(String, &str)> {
    let mut parts = s.split(':');
    let g = parts.next()?;
    let n = parts.next()?;
    let v = parts.next()?;
    if parts.next().is_some() || g.is_empty() || n.is_empty() || v.is_empty() {
        return None;
    }
    let name = format!("{g}:{n}");
    safe_name(&name)?;
    Some((name, v))
}
pub(crate) fn gradle_static(a: &mut Analysis, m: &str, p: &str, s: &str) {
    for line in s.lines().take(100000) {
        let line = line.trim();
        for (prefix, k) in [
            ("implementation", Direct),
            ("api", Direct),
            ("testImplementation", Dev),
            ("androidTestImplementation", Dev),
            ("runtimeOnly", Optional),
            ("compileOnly", Build),
            ("kapt", Build),
            ("ksp", Build),
        ] {
            let Some(rest) = line.strip_prefix(prefix) else {
                continue;
            };
            let rest = rest.trim_start();
            let rest = rest.strip_prefix('(').unwrap_or(rest).trim_start();
            let Some(q) = rest.chars().next().filter(|c| matches!(c, '\'' | '"')) else {
                continue;
            };
            if let Some(end) = rest[1..].find(q) {
                let lit = &rest[1..1 + end];
                if !lit.contains('$') {
                    if let Some((name, v)) = coordinate(lit) {
                        need(a, m, p, Java, k, &name, v)
                    }
                }
            }
        }
    }
}
pub(crate) fn gradle_wrapper(a: &mut Analysis, m: &str, p: &str, s: &str) {
    for line in s.lines().take(1000) {
        if let Some(url) = line.trim().strip_prefix("distributionUrl=") {
            let url = url.replace("\\:", ":");
            let allowed = url
                .strip_prefix("https://services.gradle.org/distributions/")
                .or_else(|| url.strip_prefix("https://downloads.gradle.org/distributions/"));
            if let Some(v) = allowed
                .and_then(|v| v.strip_prefix("gradle-"))
                .and_then(|v| {
                    v.strip_suffix("-bin.zip")
                        .or_else(|| v.strip_suffix("-all.zip"))
                })
            {
                if v.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b))
                {
                    need(a, m, p, Java, Tool, "gradle", v)
                }
            } else {
                issue(a,m,"wrapper_source","review","Gradle wrapper distribution is not a recognized official URL; no URL followed or displayed.")
            }
        }
    }
}
pub(crate) fn gradle_lock(a: &mut Analysis, m: &str, p: &str, s: &str) -> bool {
    let mut valid = false;
    for line in s.lines().take(100000) {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') || l.starts_with("empty=") {
            continue;
        }
        let Some((left, _)) = l.split_once('=') else {
            return false;
        };
        let Some((name, v)) = coordinate(left) else {
            return false;
        };
        entry(a, m, p, Java, &name, v, vec![]);
        valid = true
    }
    valid || s.contains("empty=")
}
pub(crate) fn gradle_catalog(a: &mut Analysis, m: &str, p: &str, v: &V) {
    if let Some(libs) = v["libraries"].as_object() {
        for x in libs.values() {
            if let Some(s) = x.as_str() {
                if let Some((n, v)) = coordinate(s) {
                    need(a, m, p, Java, Direct, &n, v)
                }
                continue;
            }
            let name = x["module"]
                .as_str()
                .map(str::to_owned)
                .or_else(|| Some(format!("{}:{}", x["group"].as_str()?, x["name"].as_str()?)));
            let version = x["version"]
                .as_str()
                .or_else(|| {
                    x["version"]["ref"]
                        .as_str()
                        .and_then(|r| v["versions"][r].as_str())
                })
                .unwrap_or("(managed version)");
            if let Some(n) = name {
                need(a, m, p, Java, Direct, &n, version)
            }
        }
    }
    issue(a,m,"gradle_catalog","review","Version catalog declarations are not the effective selected graph; native Gradle platform and constraints still apply.")
}
pub(crate) fn gem_lock(a: &mut Analysis, m: &str, p: &str, s: &str) -> bool {
    let mut in_specs = false;
    let mut direct = false;
    let mut name = String::new();
    let mut version = String::new();
    let mut deps = Vec::new();
    let mut recognized = false;
    for line in s.lines().take(100000) {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        if !line.starts_with(' ') {
            entry(a, m, p, Ruby, &name, &version, std::mem::take(&mut deps));
            name.clear();
            version.clear();
            in_specs = false;
            direct = t == "DEPENDENCIES";
            if matches!(
                t,
                "GEM" | "GIT" | "PATH" | "DEPENDENCIES" | "BUNDLED WITH" | "RUBY VERSION"
            ) {
                recognized = true
            }
            continue;
        }
        if t == "specs:" {
            in_specs = true;
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        if in_specs && indent == 4 {
            if let Some((n, v)) = t.split_once(" (") {
                entry(a, m, p, Ruby, &name, &version, std::mem::take(&mut deps));
                name = n.into();
                version = v.trim_end_matches(')').into()
            }
        } else if in_specs && indent >= 6 {
            if let Some(n) = t.split_whitespace().next() {
                deps.push(n.into())
            }
        } else if direct && indent == 2 {
            let n = t
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_end_matches('!');
            let v = t
                .split_once(" (")
                .map(|(_, v)| v.trim_end_matches(')'))
                .unwrap_or("*");
            need(a, m, p, Ruby, Direct, n, v)
        }
    }
    entry(a, m, p, Ruby, &name, &version, deps);
    recognized
}
/// Strip JSONC comments and trailing commas without changing quoted strings.
pub(crate) fn jsonc(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    let mut quoted = false;
    let mut escaped = false;
    while i < b.len() {
        let ch = b[i];
        if quoted {
            out.push(ch);
            if escaped {
                escaped = false
            } else if ch == b'\\' {
                escaped = true
            } else if ch == b'"' {
                quoted = false
            }
            i += 1;
            continue;
        }
        if ch == b'"' {
            quoted = true;
            out.push(ch);
            i += 1;
            continue;
        }
        if b.get(i..i + 2) == Some(b"//") {
            i += 2;
            while i < b.len() && b[i] != b'\n' {
                i += 1
            }
            out.push(b' ');
            continue;
        }
        if b.get(i..i + 2) == Some(b"/*") {
            i += 2;
            while i + 1 < b.len() && b.get(i..i + 2) != Some(b"*/") {
                i += 1
            }
            if i + 1 >= b.len() {
                return None;
            }
            i += 2;
            out.push(b' ');
            continue;
        }
        out.push(ch);
        i += 1
    }
    if quoted {
        return None;
    }
    let mut final_bytes = Vec::with_capacity(out.len());
    let mut quoted = false;
    let mut escaped = false;
    for (i, &ch) in out.iter().enumerate() {
        if quoted {
            final_bytes.push(ch);
            if escaped {
                escaped = false
            } else if ch == b'\\' {
                escaped = true
            } else if ch == b'"' {
                quoted = false
            }
            continue;
        }
        if ch == b'"' {
            quoted = true
        }
        if ch == b','
            && matches!(
                out[i + 1..].iter().find(|c| !c.is_ascii_whitespace()),
                Some(b'}' | b']')
            )
        {
            continue;
        }
        final_bytes.push(ch)
    }
    String::from_utf8(final_bytes).ok()
}
pub(crate) fn bun_lock(a: &mut Analysis, m: &str, p: &str, s: &str) -> bool {
    let Some(s) = jsonc(s) else { return false };
    let Ok(v) = super::manifests::json(&s) else {
        return false;
    };
    let Some(packages) = v["packages"].as_object() else {
        return false;
    };
    for x in packages.values() {
        let Some(id) = x.get(0).and_then(V::as_str) else {
            continue;
        };
        let Some((n, ver)) = id.rsplit_once('@') else {
            continue;
        };
        let mut deps = Vec::new();
        for x in x.as_array().into_iter().flatten().filter(|x| x.is_object()) {
            for f in ["dependencies", "optionalDependencies", "peerDependencies"] {
                if let Some(map) = x[f].as_object() {
                    deps.extend(map.keys().take(256).cloned())
                }
            }
        }
        entry(a, m, p, Node, n, ver, deps)
    }
    need(a, m, p, Node, Tool, "bun", "*");
    issue(a,m,"bun_inventory","review","Text lock entries decoded; Bun aliases, workspace links and peer variants still require native resolution.");
    true
}
