//! Native npm dry-run for a bounded registry-only snapshot. No project code/config is copied.
use crate::{
    fs::bounded_read,
    model::*,
    probe::{isolated_command, run_bounded, safe_dir, PreparedProbe},
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as V};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolutionEvidence {
    pub status: String,
    pub manager: String,
    pub runtime_sha256: String,
    #[serde(default)]
    pub manager_sha256: Option<String>,
    pub manager_version: Option<String>,
    pub workspace_sha256: Option<String>,
    pub workspace_count: usize,
    pub manifest_sha256: String,
    pub lock_sha256: String,
    #[serde(default)]
    pub metadata_sha256: Option<String>,
    #[serde(default)]
    pub metadata_count: usize,
    pub elapsed_ms: u64,
    pub explanation: String,
    #[serde(default)]
    pub native_edges: Vec<crate::NativeModuleEdge>,
}
pub struct NpmSnapshot {
    manifest: V,
    lock: V,
    workspaces: std::collections::BTreeMap<String, V>,
    workspace_sha256: Option<String>,
    manifest_sha256: String,
    lock_sha256: String,
}
pub(crate) fn name(n: &str) -> bool {
    let valid = |s: &str| {
        !s.is_empty()
            && s.len() <= 128
            && !s.starts_with('.')
            && !s.ends_with('.')
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    };
    if let Some(n) = n.strip_prefix('@') {
        n.split_once('/').is_some_and(|(a, b)| valid(a) && valid(b))
    } else {
        valid(n)
    }
}
fn range(v: &str) -> bool {
    v.len() <= 180 && v.parse::<node_semver::Range>().is_ok()
}
fn path_key(p: &str) -> bool {
    if p.len() > 512 {
        return false;
    }
    let Some(rest) = p.strip_prefix("node_modules/") else {
        return false;
    };
    let parts: Vec<_> = rest.split("/node_modules/").collect();
    parts.len() <= 32 && parts.iter().all(|p| name(p))
}
fn safe_deps(v: &V) -> Option<V> {
    let m = v.as_object()?;
    if m.len() > 5000 {
        return None;
    }
    if m.iter()
        .all(|(n, r)| name(n) && r.as_str().is_some_and(range))
    {
        Some(v.clone())
    } else {
        None
    }
}
pub(crate) fn simple_strings(v: &V) -> bool {
    v.as_array().is_some_and(|a| {
        a.len() <= 32
            && a.iter().all(|v| {
                v.as_str().is_some_and(|s| {
                    s.len() <= 32
                        && s.bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"!_-".contains(&b))
                })
            })
    })
}
fn clean_entry(v: &V, root: bool) -> Option<V> {
    let obj = v.as_object()?;
    let mut out = Map::new();
    if [
        "workspaces",
        "overrides",
        "resolutions",
        "link",
        "hasShrinkwrap",
        "devEngines",
        "installConfig",
    ]
    .iter()
    .any(|k| obj.get(*k).is_some_and(|x| x != false && !x.is_null()))
    {
        return None;
    }
    for (k, x) in obj {
        let ok = match k.as_str() {
            "name" => x.as_str().is_some_and(name),
            "version" => x
                .as_str()
                .is_some_and(|s| s.len() <= 100 && s.parse::<node_semver::Version>().is_ok()),
            "dependencies" | "devDependencies" | "optionalDependencies" | "peerDependencies" => {
                safe_deps(x).is_some()
            }
            "peerDependenciesMeta" => x.as_object().is_some_and(|m| {
                m.len() <= 5000
                    && m.iter().all(|(n, v)| {
                        name(n)
                            && v.as_object().is_some_and(|o| {
                                o.keys().all(|k| k == "optional")
                                    && o.get("optional").is_none_or(V::is_boolean)
                            })
                    })
            }),
            "engines" => x.as_object().is_some_and(|m| {
                m.len() <= 32
                    && m.iter()
                        .all(|(k, v)| name(k) && v.as_str().is_some_and(range))
            }),
            "os" | "cpu" | "libc" => simple_strings(x),
            "bundleDependencies" | "bundledDependencies" => x
                .as_array()
                .is_some_and(|a| a.len() <= 5000 && a.iter().all(|n| n.as_str().is_some_and(name))),
            "private" | "dev" | "optional" | "devOptional" | "peer" | "hasInstallScript"
            | "inBundle" => x.is_boolean(),
            "resolved" if !root => x.as_str().is_some_and(|s| {
                s.len() <= 1024
                    && s.strip_prefix("https://registry.npmjs.org/")
                        .is_some_and(|s| {
                            !s.is_empty()
                                && !s.contains("..")
                                && s.bytes()
                                    .all(|b| b.is_ascii_alphanumeric() || b"/@._-%".contains(&b))
                                && s.ends_with(".tgz")
                        })
            }),
            "integrity" if !root => x.as_str().is_some_and(|s| {
                s.len() <= 1024
                    && s.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"=-+/ ".contains(&b))
            }),
            "packageManager" if root => x.as_str().is_some_and(|s| {
                s.strip_prefix("npm@")
                    .is_some_and(|v| v.parse::<node_semver::Version>().is_ok())
            }),
            // Exclude scripts, bins, metadata, paths and unknown fields rather than copying code or URLs.
            _ => continue,
        };
        if !ok {
            return None;
        }
        out.insert(k.clone(), x.clone());
    }
    if !root && out.get("version").is_none() {
        return None;
    }
    Some(V::Object(out))
}

fn workspace_path(s: &str) -> bool {
    let segments: Vec<_> = s.split('/').collect();
    !s.is_empty()
        && s.len() <= 240
        && segments.len() <= 3
        && segments.iter().all(|p| {
            !p.is_empty()
                && !p.starts_with('.')
                && !p.ends_with('.')
                && p.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
                && !matches!(
                    p.to_ascii_lowercase().as_str(),
                    "node_modules"
                        | "vendor"
                        | "target"
                        | "dist"
                        | "build"
                        | "con"
                        | "prn"
                        | "aux"
                        | "nul"
                        | "com1"
                        | "com2"
                        | "com3"
                        | "com4"
                        | "com5"
                        | "com6"
                        | "com7"
                        | "com8"
                        | "com9"
                        | "lpt1"
                        | "lpt2"
                        | "lpt3"
                        | "lpt4"
                        | "lpt5"
                        | "lpt6"
                        | "lpt7"
                        | "lpt8"
                        | "lpt9"
                )
        })
}
fn workspace_paths(root: &Path, m: &V) -> Result<Vec<String>, &'static str> {
    let Some(w) = m.get("workspaces") else {
        return Ok(vec![]);
    };
    let list = w.as_array().ok_or("unsupported_workspace_pattern")?;
    if list.is_empty() || list.len() > 32 {
        return Err("unsupported_workspace_pattern");
    }
    let mut paths = std::collections::BTreeSet::new();
    for item in list {
        let s = item.as_str().ok_or("unsupported_workspace_pattern")?;
        if let Some(base) = s.strip_suffix("/*") {
            if !workspace_path(base) {
                return Err("unsupported_workspace_pattern");
            }
            let dir = root.join(base);
            if !safe_dir(&dir) || !dir.is_dir() {
                return Err("workspace_directory_unavailable");
            }
            let mut count = 0;
            for e in fs::read_dir(&dir).map_err(|_| "workspace_directory_unavailable")? {
                count += 1;
                if count > 128 {
                    return Err("workspace_limit");
                }
                let e = e.map_err(|_| "workspace_directory_unavailable")?;
                let meta = fs::symlink_metadata(e.path())
                    .map_err(|_| "workspace_directory_unavailable")?;
                if crate::fs::reparse(&meta) {
                    return Err("workspace_link");
                }
                if !meta.is_dir() || !e.path().join("package.json").exists() {
                    continue;
                }
                let n = e.file_name().into_string().map_err(|_| "workspace_path")?;
                let rel = format!("{base}/{n}");
                if !workspace_path(&rel) {
                    return Err("workspace_path");
                }
                paths.insert(rel);
            }
        } else {
            if !workspace_path(s) {
                return Err("unsupported_workspace_pattern");
            }
            paths.insert(s.into());
        }
    }
    if paths.is_empty() || paths.len() > 32 {
        return Err("workspace_limit");
    }
    let mut folded = std::collections::BTreeSet::new();
    for p in &paths {
        if !folded.insert(p.to_ascii_lowercase()) {
            return Err("workspace_case_conflict");
        }
    }
    // Do not flatten nested workspaces with overlapping roots.
    for p in &paths {
        if paths
            .iter()
            .any(|other| other != p && p.starts_with(&format!("{other}/")))
        {
            return Err("nested_workspaces");
        }
    }
    Ok(paths.into_iter().collect())
}
fn without_workspaces(v: &V) -> V {
    let mut v = v.clone();
    if let Some(m) = v.as_object_mut() {
        m.remove("workspaces");
    }
    v
}

impl NpmSnapshot {
    pub fn prepare(a: &Analysis) -> Result<Self, &'static str> {
        if a.truncated {
            return Err("scan_truncated");
        }
        let root = PathBuf::from(&a.root);
        if a.files.iter().any(|f| {
            matches!(
                f.path.as_str(),
                "npm-shrinkwrap.json" | "pnpm-lock.yaml" | "yarn.lock" | "bun.lock" | "bun.lockb"
            )
        }) {
            return Err("manager_conflict");
        }
        if a.issues
            .iter()
            .any(|i| i.module == "." && i.code == "external_config")
        {
            return Err("external_config_review");
        }
        let read = |n: &str| -> Result<(V, String), &'static str> {
            let expected = a
                .files
                .iter()
                .find(|f| f.path == n && f.status == "parsed")
                .and_then(|f| f.sha256.as_ref())
                .ok_or("missing_lock_or_manifest")?;
            let data = bounded_read(&root, &root.join(n), 8 * 1024 * 1024)
                .map_err(|_| "snapshot_unreadable")?;
            let hash = format!("{:x}", Sha256::digest(&data));
            if &hash != expected {
                return Err("snapshot_changed");
            }
            let s = std::str::from_utf8(&data).map_err(|_| "snapshot_encoding")?;
            let v = crate::manifests::json(s.trim_start_matches('\u{feff}'))
                .map_err(|_| "snapshot_invalid")?;
            Ok((v, hash))
        };
        let (m, mhash) = read("package.json")?;
        let (l, lhash) = read("package-lock.json")?;
        let mut workspaces = std::collections::BTreeMap::new();
        for p in workspace_paths(&root, &m)? {
            let (v, hash) = read(&format!("{p}/package.json"))?;
            if a.issues
                .iter()
                .any(|i| i.module == p && i.code == "external_config")
            {
                return Err("external_config_review");
            }
            workspaces.insert(p, (v, hash));
        }
        Self::from_parts(&m, &l, mhash, lhash, workspaces)
    }

    #[cfg(test)]
    fn from_values(m: &V, l: &V, mhash: String, lhash: String) -> Result<Self, &'static str> {
        Self::from_parts(m, l, mhash, lhash, std::collections::BTreeMap::new())
    }
    fn from_parts(
        m: &V,
        l: &V,
        mhash: String,
        lhash: String,
        workspaces: std::collections::BTreeMap<String, (V, String)>,
    ) -> Result<Self, &'static str> {
        if m.get("workspaces").is_some() && workspaces.is_empty() {
            return Err("unsupported_workspace_pattern");
        }
        let mut manifest =
            clean_entry(&without_workspaces(m), true).ok_or("unsupported_manifest")?;
        if l["lockfileVersion"].as_u64() != Some(3) {
            return Err("unsupported_lock_version");
        }
        let entries = l["packages"].as_object().ok_or("unsupported_lock")?;
        if entries.len() > 5000 || !entries.contains_key("") {
            return Err("unsupported_lock");
        }
        if m.get("workspaces") != entries[""].get("workspaces") {
            return Err("workspace_lock_mismatch");
        }
        let paths: Vec<_> = workspaces.keys().cloned().collect();
        let mut workspace_names = std::collections::BTreeMap::new();
        let mut clean_workspaces = std::collections::BTreeMap::new();
        let mut fingerprint = Sha256::new();
        for (p, (v, hash)) in workspaces {
            let clean = clean_entry(&v, true).ok_or("unsupported_workspace_manifest")?;
            let n = clean["name"]
                .as_str()
                .filter(|n| name(n))
                .ok_or("workspace_name")?;
            if clean["version"].as_str().is_none()
                || workspace_names.insert(n.to_owned(), p.clone()).is_some()
            {
                return Err("workspace_name_conflict");
            }
            if clean.get("packageManager").is_some() {
                return Err("workspace_manager_pin");
            }
            fingerprint.update(p.as_bytes());
            fingerprint.update([0]);
            fingerprint.update(hash.as_bytes());
            fingerprint.update([0]);
            clean_workspaces.insert(p, clean);
        }
        let workspace_sha256 = if paths.is_empty() {
            None
        } else {
            Some(format!("{:x}", fingerprint.finalize()))
        };
        if !paths.is_empty() {
            manifest["workspaces"] = serde_json::json!(paths)
        }
        let mut clean = Map::new();
        for (p, x) in entries {
            if p.is_empty() {
                let mut value =
                    clean_entry(&without_workspaces(x), true).ok_or("unsupported_lock_entry")?;
                if !paths.is_empty() {
                    value["workspaces"] = serde_json::json!(paths)
                }
                clean.insert(p.clone(), value);
                continue;
            }
            if x["link"] == true {
                let target = x["resolved"].as_str().ok_or("unsupported_workspace_link")?;
                let n = p
                    .strip_prefix("node_modules/")
                    .ok_or("unsupported_workspace_link")?;
                if workspace_names.get(n).map(String::as_str) != Some(target)
                    || x.as_object().is_none_or(|o| {
                        o.keys().any(|k| !matches!(k.as_str(), "resolved" | "link"))
                    })
                {
                    return Err("unsupported_workspace_link");
                }
                clean.insert(
                    p.clone(),
                    serde_json::json!({"resolved":target,"link":true}),
                );
                continue;
            }
            let workspace_entry = clean_workspaces.contains_key(p);
            let nested = paths.iter().any(|w| {
                p.strip_prefix(w)
                    .and_then(|s| s.strip_prefix('/'))
                    .is_some_and(path_key)
            });
            if !workspace_entry && !nested && !path_key(p) {
                return Err("unsupported_lock_path");
            }
            let row = clean_entry(x, false).ok_or("unsupported_lock_entry")?;
            if workspace_entry {
                let m = &clean_workspaces[p];
                if row["name"] != m["name"] || row["version"] != m["version"] {
                    return Err("workspace_lock_mismatch");
                }
            }
            clean.insert(p.clone(), row);
        }
        for (n, p) in workspace_names {
            if !clean.contains_key(&p)
                || clean
                    .get(&format!("node_modules/{n}"))
                    .is_none_or(|v| v["link"] != true)
            {
                return Err("workspace_lock_mismatch");
            }
        }
        let mut lock = Map::new();
        lock.insert("lockfileVersion".into(), V::from(3));
        lock.insert("requires".into(), V::Bool(true));
        lock.insert("packages".into(), V::Object(clean));
        for k in ["name", "version"] {
            if let Some(v) = manifest.get(k) {
                lock.insert(k.into(), v.clone());
            }
        }
        Ok(Self {
            manifest,
            lock: V::Object(lock),
            manifest_sha256: mhash,
            lock_sha256: lhash,
            workspaces: clean_workspaces,
            workspace_sha256,
        })
    }

    pub fn manifest_sha256(&self) -> &str {
        &self.manifest_sha256
    }
    pub fn lock_sha256(&self) -> &str {
        &self.lock_sha256
    }
    pub fn workspace_sha256(&self) -> Option<&str> {
        self.workspace_sha256.as_deref()
    }
    pub fn workspace_count(&self) -> usize {
        self.workspaces.len()
    }
    pub fn run(self, approved: PreparedProbe, scratch: &Path) -> ResolutionEvidence {
        let now = Instant::now();
        let mut manager_version = None;
        let result = self.execute(&approved, scratch, &mut manager_version);
        let (status,explanation)=match result{
   Ok(())=>("native_dry_run_passed","npm ci --dry-run completed on the bounded registry/workspace sanitized snapshot with offline mode and scripts disabled. Not an installation or integrity verification."),
   Err("nonzero_exit")=>("native_review","npm returned nonzero. Lock inconsistency, unavailable offline cache, peer constraints or tool failure require review; no specific cause inferred."),
   Err(e)=>(e,"Native dry-run was unavailable or interrupted. No readiness or compatibility claim.")
  };
        ResolutionEvidence {
            status: status.into(),
            manager: "npm".into(),
            manager_version,
            workspace_count: self.workspaces.len(),
            workspace_sha256: self.workspace_sha256.clone(),
            runtime_sha256: approved.sha256().to_owned(),
            manager_sha256: None,
            manifest_sha256: self.manifest_sha256,
            lock_sha256: self.lock_sha256,
            metadata_sha256: None,
            metadata_count: 0,
            elapsed_ms: now.elapsed().as_millis() as u64,
            explanation: explanation.into(),
            native_edges: Vec::new(),
        }
    }
    fn execute(
        &self,
        approved: &PreparedProbe,
        scratch: &Path,
        manager_version: &mut Option<String>,
    ) -> Result<(), &'static str> {
        if approved.mode() != "clean"
            || !approved
                .path()
                .file_name()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.eq_ignore_ascii_case("node.exe"))
        {
            return Err("invalid_runtime");
        }
        let base = approved.path().parent().ok_or("npm_unavailable")?;
        let cli = base.join("node_modules/npm/bin/npm-cli.js");
        // Read/containment check for the expected npm entrypoint; user must trust the complete Node/npm installation.
        bounded_read(base, &cli, 1024 * 1024).map_err(|_| "npm_unavailable")?;
        if !safe_dir(scratch) || !scratch.is_dir() {
            return Err("unsafe_scratch");
        }
        crate::probe::ensure_scratch(scratch)?;
        let work = scratch.join(format!(
            "npm-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|_| "clock")?
                .as_nanos()
        ));
        fs::create_dir(&work).map_err(|_| "scratch_failed")?;
        let result = (|| {
            let save = |n: &str, v: &V| {
                fs::write(
                    work.join(n),
                    serde_json::to_vec(v).map_err(|_| "snapshot_invalid")?,
                )
                .map_err(|_| "scratch_failed")
            };
            save("package.json", &self.manifest)?;
            save("package-lock.json", &self.lock)?;
            for (p, v) in &self.workspaces {
                fs::create_dir_all(work.join(p)).map_err(|_| "scratch_failed")?;
                save(&format!("{p}/package.json"), v)?;
            }
            fs::write(work.join("empty.npmrc"), b"").map_err(|_| "scratch_failed")?;
            fs::write(work.join("global.npmrc"), b"").map_err(|_| "scratch_failed")?;
            let mut version_cmd = isolated_command(approved.path(), &work)?;
            version_cmd
                .arg(&cli)
                .arg("--version")
                .arg("--userconfig")
                .arg(work.join("empty.npmrc"))
                .arg("--globalconfig")
                .arg(work.join("global.npmrc"))
                .arg("--cache")
                .arg(work.join("cache"))
                .arg("--offline");
            let (v, _) = run_bounded(version_cmd, &work, Duration::from_secs(8))?;
            let v = v.trim();
            if v.len() > 100 || v.parse::<node_semver::Version>().is_err() {
                return Err("unrecognized_manager_version");
            }
            *manager_version = Some(v.to_owned());
            if self
                .manifest
                .get("packageManager")
                .and_then(V::as_str)
                .is_some_and(|pin| pin.strip_prefix("npm@") != Some(v))
            {
                return Err("manager_pin_mismatch");
            }
            for n in ["stdout.txt", "stderr.txt"] {
                fs::remove_file(work.join(n)).map_err(|_| "scratch_failed")?;
            }
            let mut cmd = isolated_command(approved.path(), &work)?;
            cmd.arg(&cli)
                .args([
                    "ci",
                    "--dry-run",
                    "--offline",
                    "--ignore-scripts",
                    "--no-audit",
                    "--no-fund",
                    "--no-bin-links",
                    "--no-update-notifier",
                    "--cache",
                ])
                .arg(work.join("cache"))
                .arg("--userconfig")
                .arg(work.join("empty.npmrc"))
                .arg("--globalconfig")
                .arg(work.join("global.npmrc"))
                .arg("--registry=https://registry.npmjs.org/");
            run_bounded(cmd, &work, Duration::from_secs(30)).map(|_| ())
        })();
        for n in [
            "package.json",
            "package-lock.json",
            "empty.npmrc",
            "global.npmrc",
            "stdout.txt",
            "stderr.txt",
        ] {
            let _ = fs::remove_file(work.join(n));
        }
        for p in self.workspaces.keys() {
            let _ = fs::remove_file(work.join(p).join("package.json"));
        }
        // npm can create an offline log/cache directory. It stays inside app-owned diagnostic scratch.
        let _ = fs::remove_dir(&work);
        result
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snapshot_removes_scripts_rejects_remote_and_workspace() {
        let m = serde_json::json!({"name":"app","version":"1.0.0","dependencies":{"foo":"^1.0.0"},"scripts":{"postinstall":"secret"}});
        let l = serde_json::json!({"lockfileVersion":3,"packages":{"":{"dependencies":{"foo":"^1.0.0"}},"node_modules/foo":{"version":"1.0.0","resolved":"https://registry.npmjs.org/foo/-/foo-1.0.0.tgz"}}});
        let a = NpmSnapshot::from_values(&m, &l, "a".into(), "b".into()).unwrap();
        assert!(a.manifest.get("scripts").is_none());
        let mut bad = m.clone();
        bad["dependencies"]["foo"] = V::from("git+https://secret");
        assert!(NpmSnapshot::from_values(&bad, &l, "a".into(), "b".into()).is_err());
        bad = m.clone();
        bad["workspaces"] = serde_json::json!(["packages/*"]);
        assert!(NpmSnapshot::from_values(&bad, &l, "a".into(), "b".into()).is_err());
        assert!(path_key("node_modules/@foo/bar/node_modules/baz"));
        assert!(!path_key("node_modules/../bad"));
        assert!(!path_key("node_modules/foo/../../bad"));
    }
}
