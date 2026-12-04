//! Exact lockfile identity where the format provides it. No execution or network.
use crate::model::*;
use serde_json::Value as V;
use std::collections::{BTreeMap, BTreeSet};
fn edge(
    a: &mut Analysis,
    p: &str,
    from: usize,
    dependency: &str,
    targets: &[usize],
    unsupported: bool,
) {
    if a.edges.len() >= 30000 {
        a.truncated = true;
        return;
    }
    let Some(dependency) = safe_name(dependency) else {
        a.truncated = true;
        return;
    };
    let (status, candidate) = if unsupported {
        ("unsupported_reference", None)
    } else {
        match targets {
            [id] => ("exact_lock_reference", Some(format!("entry-{id}"))),
            [] => ("unresolved", None),
            _ => ("ambiguous", None),
        }
    };
    a.edges.push(GraphEdge {
        source: p.into(),
        from: format!("entry-{from}"),
        dependency,
        candidate,
        status: status.into(),
    });
}
// A lock row carries explicit format provenance, identity and adjacency.
#[allow(clippy::too_many_arguments)]
fn add(
    a: &mut Analysis,
    m: &str,
    p: &str,
    e: Ecosystem,
    id: usize,
    n: &str,
    v: &str,
    deps: Vec<String>,
) -> bool {
    if v.is_empty() || safe_name(n).is_none() {
        a.truncated = true;
        return false;
    }
    let old = a.locked.len();
    add_locked(
        a,
        Locked {
            module: m.into(),
            ecosystem: e,
            name: n.into(),
            version: v.into(),
            locator: format!("entry-{id}"),
            source: p.into(),
            dependencies: deps,
        },
    );
    a.locked.len() > old
}
fn deps(v: &V) -> Vec<String> {
    v.as_object()
        .into_iter()
        .flatten()
        .map(|(k, _)| k.clone())
        .take(257)
        .collect()
}
fn cargo_ref(s: &str) -> Option<(&str, Option<&str>, Option<&str>)> {
    if s.len() > 2048 {
        return None;
    }
    let (n, tail) = s.split_once(' ').map_or((s, ""), |(n, t)| (n, t));
    safe_name(n)?;
    if tail.is_empty() {
        return Some((n, None, None));
    }
    let (v, source) = tail
        .split_once(' ')
        .map_or((tail, None), |(v, s)| (v, Some(s)));
    if semver::Version::parse(v).is_err() {
        return None;
    }
    let source = match source {
        None => None,
        Some(s) => Some(s.strip_prefix('(')?.strip_suffix(')')?),
    };
    Some((n, Some(v), source))
}
pub(crate) fn cargo(a: &mut Analysis, m: &str, p: &str, v: &V) {
    let Some(packages) = v["package"].as_array() else {
        issue(
            a,
            m,
            "cargo_lock_shape",
            "review",
            "Cargo lock has no recognized package array.",
        );
        return;
    };
    if packages.len() > MAX_LOCKED {
        a.truncated = true;
    }
    let mut names: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    let mut versions: BTreeMap<(&str, &str), Vec<usize>> = BTreeMap::new();
    let mut sources: BTreeMap<(&str, &str, &str), Vec<usize>> = BTreeMap::new();
    let mut accepted = BTreeSet::new();
    for (i, x) in packages.iter().take(MAX_LOCKED).enumerate() {
        let Some(n) = x["name"].as_str() else {
            a.truncated = true;
            continue;
        };
        let Some(ver) = x["version"]
            .as_str()
            .filter(|v| semver::Version::parse(v).is_ok())
        else {
            a.truncated = true;
            continue;
        };
        let source = x["source"].as_str().unwrap_or("");
        let d = x["dependencies"].as_array();
        if d.is_some_and(|d| d.len() > 256) {
            a.truncated = true
        }
        let names_only = d
            .into_iter()
            .flatten()
            .take(256)
            .filter_map(|d| cargo_ref(d.as_str()?).map(|x| x.0.to_owned()))
            .collect();
        if add(a, m, p, Ecosystem::Rust, i, n, ver, names_only) {
            accepted.insert(i);
            names.entry(n).or_default().push(i);
            versions.entry((n, ver)).or_default().push(i);
            sources.entry((n, ver, source)).or_default().push(i);
        }
    }
    for &i in &accepted {
        let Some(ds) = packages[i]["dependencies"].as_array() else {
            continue;
        };
        for d in ds.iter().take(256) {
            if a.edges.len() >= 30000 {
                a.truncated = true;
                return;
            }
            let Some((n, ver, source)) = d.as_str().and_then(cargo_ref) else {
                a.truncated = true;
                continue;
            };
            let targets = match (ver, source) {
                (Some(v), Some(s)) => sources.get(&(n, v, s)),
                (Some(v), None) => versions.get(&(n, v)),
                (None, None) => names.get(n),
                _ => None,
            };
            edge(a, p, i, n, targets.map(Vec::as_slice).unwrap_or(&[]), false);
        }
    }
    // Raw repository URLs and paths are intentionally not exposed.
}
pub(crate) fn nuget(a: &mut Analysis, m: &str, p: &str, v: &V) {
    let Some(frameworks) = v["dependencies"].as_object() else {
        issue(
            a,
            m,
            "nuget_lock_shape",
            "review",
            "NuGet lock has no recognized target-framework map.",
        );
        return;
    };
    let mut id = 0usize;
    for (_tfm, rows) in frameworks {
        let Some(rows) = rows.as_object() else {
            a.truncated = true;
            continue;
        };
        let mut index: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        let mut accepted = vec![];
        for (n, x) in rows {
            if id >= MAX_LOCKED {
                a.truncated = true;
                return;
            }
            let this = id;
            id += 1;
            let Some(ver) = x["resolved"].as_str() else {
                issue(
                    a,
                    m,
                    "nuget_unresolved_project",
                    "review",
                    "NuGet project or unresolved entry requires native restore review.",
                );
                continue;
            };
            let ds = deps(&x["dependencies"]);
            if ds.len() > 256 {
                a.truncated = true;
            }
            if add(a, m, p, Ecosystem::Dotnet, this, n, ver, ds) {
                index.entry(n.to_ascii_lowercase()).or_default().push(this);
                accepted.push((this, x));
            }
        }
        for (i, x) in accepted {
            for dep in deps(&x["dependencies"]).iter().take(256) {
                if a.edges.len() >= 30000 {
                    a.truncated = true;
                    return;
                }
                edge(
                    a,
                    p,
                    i,
                    dep,
                    index
                        .get(&dep.to_ascii_lowercase())
                        .map(Vec::as_slice)
                        .unwrap_or(&[]),
                    false,
                );
            }
        }
    }
}
fn pnpm_key(s: &str) -> Option<(&str, &str)> {
    // v9 snapshots retain peer context after the exact name@version.
    if s.len() > 1024 || s.contains("://") || s.contains('\\') {
        return None;
    }
    let base = s.split('(').next()?;
    let (name, ver) = base.rsplit_once('@')?;
    safe_name(name)?;
    semver::Version::parse(ver).ok()?;
    Some((name, ver))
}
pub(crate) fn pnpm(a: &mut Analysis, m: &str, p: &str, v: &V) -> bool {
    let version = v["lockfileVersion"]
        .as_str()
        .map(str::to_owned)
        .or_else(|| v["lockfileVersion"].as_f64().map(|n| n.to_string()));
    if !version.as_deref().is_some_and(|v| v == "9" || v == "9.0") {
        return false;
    }
    let Some(snapshots) = v["snapshots"].as_object() else {
        return false;
    };
    let mut index: BTreeMap<&str, usize> = BTreeMap::new();
    let mut accepted = vec![];
    for (i, (key, x)) in snapshots.iter().enumerate() {
        if i >= MAX_LOCKED {
            a.truncated = true;
            break;
        }
        let Some((name, ver)) = pnpm_key(key) else {
            issue(
                a,
                m,
                "pnpm_snapshot_reference",
                "review",
                "Non-registry snapshot requires native resolution.",
            );
            continue;
        };
        let mut d = deps(&x["dependencies"]);
        d.extend(deps(&x["optionalDependencies"]));
        if d.len() > 256 {
            a.truncated = true;
        }
        if add(a, m, p, Ecosystem::Node, i, name, ver, d) {
            index.insert(key.as_str(), i);
            accepted.push((i, x));
        }
    }
    for (i, x) in accepted {
        let mut count = 0;
        for key in ["dependencies", "optionalDependencies"] {
            for (n, value) in x[key].as_object().into_iter().flatten() {
                if count >= 256 {
                    a.truncated = true;
                    break;
                }
                count += 1;
                if a.edges.len() >= 30000 {
                    a.truncated = true;
                    return true;
                }
                let target = value
                    .as_str()
                    .filter(|s| s.len() <= 1024)
                    .map(|s| format!("{n}@{s}"));
                let valid = target.as_deref().is_some_and(|s| pnpm_key(s).is_some());
                let id = target.as_deref().and_then(|s| index.get(s)).copied();
                let ids: Vec<_> = id.into_iter().collect();
                edge(a, p, i, n, &ids, !valid);
            }
        }
    }
    issue(a,m,"pnpm_snapshot_scope","review","pnpm v9 peer-qualified lock references are inspected; importer, aliases, overrides, and selected runtime require native validation.");
    true
}
