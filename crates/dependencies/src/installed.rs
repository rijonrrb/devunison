//! Installed metadata evidence. No imports, autoloading or package code.
use crate::{
    fs::{bounded_read, reparse},
    model::*,
    planner::version_match,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledCheck {
    pub module: String,
    pub ecosystem: Ecosystem,
    pub name: String,
    pub constraint: String,
    pub version: Option<String>,
    pub status: String,
    pub evidence: String,
}
fn npm_name(n: &str) -> bool {
    let segment = |s: &str| {
        !s.is_empty()
            && !s.starts_with('.')
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
            && !s.ends_with('.')
    };
    if let Some(n) = n.strip_prefix('@') {
        n.split_once('/')
            .is_some_and(|(a, b)| segment(a) && segment(b))
    } else {
        segment(n)
    }
}
fn normalized_python(n: &str) -> String {
    let mut out = String::new();
    let mut sep = false;
    for c in n.chars() {
        if matches!(c, '-' | '_' | '.') {
            if !sep {
                out.push('-')
            }
            sep = true
        } else {
            out.push(c.to_ascii_lowercase());
            sep = false
        }
    }
    out
}
fn read_json(root: &Path, p: &Path, limit: u64) -> Option<serde_json::Value> {
    let b = bounded_read(root, p, limit).ok()?;
    crate::manifests::json(std::str::from_utf8(&b).ok()?).ok()
}
fn ver(v: &str) -> Option<String> {
    let x = safe_constraint(v);
    if x == v && !x.starts_with('(') && !v.is_empty() && v.len() <= 100 {
        Some(x)
    } else {
        None
    }
}
fn npm(root: &Path, module: &Path, name: &str) -> Option<(String, String)> {
    if !npm_name(name) {
        return None;
    }
    for parent in module.ancestors().take(6) {
        if !parent.starts_with(root) {
            break;
        }
        let dir = parent.join("node_modules").join(name);
        let p = dir.join("package.json");
        // A nearer package with unreadable or linked metadata shadows ancestors.
        if fs::symlink_metadata(&dir).is_ok() {
            let v = read_json(root, &p, 128 * 1024)?;
            if v["name"].as_str() != Some(name) {
                return None;
            }
            return Some((
                ver(v["version"].as_str()?)?,
                p.strip_prefix(root)
                    .ok()?
                    .to_string_lossy()
                    .replace('\\', "/"),
            ));
        }
    }
    None
}
fn composer(root: &Path, module: &Path) -> BTreeMap<String, Vec<String>> {
    let mut map = BTreeMap::<String, Vec<String>>::new();
    let p = module.join("vendor/composer/installed.json");
    let Some(v) = read_json(root, &p, 8 * 1024 * 1024) else {
        return map;
    };
    let rows = v.as_array().or_else(|| v["packages"].as_array());
    if let Some(rows) = rows {
        for x in rows.iter().take(4000) {
            if let Some((name, v)) = x["name"]
                .as_str()
                .zip(x["version"].as_str())
                .and_then(|(n, v)| Some((safe_name(n)?, ver(v)?)))
            {
                let values = map.entry(name).or_default();
                if !values.contains(&v) {
                    values.push(v)
                }
            }
        }
    }
    map
}
fn metadata_fields(s: &str) -> Option<(String, String)> {
    let mut name = None;
    let mut version = None;
    for l in s.lines().take(512) {
        if l.is_empty() {
            break;
        }
        if let Some(v) = l.strip_prefix("Name: ") {
            if name.is_some() {
                return None;
            }
            name = safe_name(v.trim())
        }
        if let Some(v) = l.strip_prefix("Version: ") {
            if version.is_some() {
                return None;
            }
            version = ver(v.trim())
        }
    }
    Some((normalized_python(&name?), version?))
}
fn python(root: &Path, module: &Path) -> BTreeMap<String, Vec<String>> {
    let mut map = BTreeMap::<String, Vec<String>>::new();
    // A project's conventional Windows venv only. Not the ambient interpreter's environment.
    let site = module.join(".venv/Lib/site-packages");
    if !site
        .ancestors()
        .take_while(|p| p.starts_with(root))
        .all(|p| fs::symlink_metadata(p).is_ok_and(|m| m.is_dir() && !reparse(&m)))
    {
        return map;
    }
    let Ok(c) = fs::canonicalize(&site) else {
        return map;
    };
    if !c.starts_with(root) {
        return map;
    }
    let Ok(rows) = fs::read_dir(&site) else {
        return map;
    };
    let mut total = 0usize;
    for entry in rows.take(6000).filter_map(Result::ok) {
        let p = entry.path();
        if !p
            .file_name()
            .and_then(|s| s.to_str())
            .is_some_and(|s| s.ends_with(".dist-info"))
        {
            continue;
        }
        if total >= 4 * 1024 * 1024 {
            break;
        }
        let Ok(b) = bounded_read(root, &p.join("METADATA"), 256 * 1024) else {
            continue;
        };
        total += b.len();
        let Ok(s) = std::str::from_utf8(&b) else {
            continue;
        };
        if let Some((n, v)) = metadata_fields(s) {
            let values = map.entry(n).or_default();
            if !values.contains(&v) {
                values.push(v)
            }
        }
    }
    map
}
pub(crate) fn inspect(root: &Path, a: &Analysis) -> Vec<InstalledCheck> {
    let mut out = vec![];
    let mut seen = BTreeSet::new();
    let mut php = BTreeMap::<PathBuf, BTreeMap<String, Vec<String>>>::new();
    let mut py = BTreeMap::<PathBuf, BTreeMap<String, Vec<String>>>::new();
    for r in &a.requirements {
        if out.len() >= 1500 {
            break;
        }
        if !matches!(
            r.kind,
            Kind::Direct | Kind::Dev | Kind::Optional | Kind::Peer
        ) || !matches!(
            r.ecosystem,
            Ecosystem::Node | Ecosystem::Php | Ecosystem::Python
        ) || r.source.ends_with("lock.json")
            || r.source.ends_with("composer.lock")
            || r.source.ends_with("npm-shrinkwrap.json")
        {
            continue;
        }
        if !seen.insert((
            &r.module,
            r.ecosystem,
            &r.name,
            &r.constraint,
            r.kind,
            r.conditional,
        )) {
            continue;
        }
        let module = if r.module == "." {
            root.to_path_buf()
        } else {
            root.join(&r.module)
        };
        if !module.starts_with(root) {
            continue;
        }
        let (observed, evidence) = match r.ecosystem {
            Ecosystem::Node => {
                let result = npm(root, &module, &r.name);
                match result {
                    Some((v, p)) => (vec![v], p),
                    None => (
                        vec![],
                        "No readable matching node_modules metadata in scanned module/ancestors"
                            .into(),
                    ),
                }
            }
            Ecosystem::Php => {
                if php.len() >= 8 && !php.contains_key(&module) {
                    continue;
                }
                let rows = php
                    .entry(module.clone())
                    .or_insert_with(|| composer(root, &module));
                (
                    rows.get(&r.name).cloned().unwrap_or_default(),
                    "vendor/composer/installed.json metadata only".into(),
                )
            }
            Ecosystem::Python => {
                if py.len() >= 8 && !py.contains_key(&module) {
                    continue;
                }
                let rows = py
                    .entry(module.clone())
                    .or_insert_with(|| python(root, &module));
                (
                    rows.get(&normalized_python(&r.name))
                        .cloned()
                        .unwrap_or_default(),
                    "Project .venv dist-info METADATA only; interpreter not selected".into(),
                )
            }
            _ => unreachable!(),
        };
        let version = if observed.len() == 1 {
            Some(observed[0].clone())
        } else {
            None
        };
        let status = if observed.len() > 1 {
            "ambiguous"
        } else if observed.is_empty() {
            "not_observed"
        } else if r.conditional || matches!(r.kind, Kind::Peer | Kind::Optional) {
            "conditional_review"
        } else {
            match version_match(r.ecosystem, &r.constraint, &observed[0]) {
                Match::Match => "installed_metadata_match",
                Match::Mismatch => "installed_metadata_mismatch",
                Match::Unknown => "unverified",
            }
        };
        out.push(InstalledCheck {
            module: r.module.clone(),
            ecosystem: r.ecosystem,
            name: r.name.clone(),
            constraint: r.constraint.clone(),
            version,
            status: status.into(),
            evidence,
        });
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_and_metadata() {
        assert!(npm_name("@scope/pkg"));
        assert!(!npm_name("../pkg"));
        assert!(!npm_name("pkg/else"));
        assert!(!npm_name("C:foo"));
        assert_eq!(normalized_python("My_Package.Test"), "my-package-test");
        assert_eq!(
            metadata_fields("Name: My_Package\nVersion: 2.0\n\nDescription: ignore").unwrap(),
            ("my-package".into(), "2.0".into())
        );
        assert!(metadata_fields("Name: x\nName: y\nVersion: 1").is_none());
    }
}
