//! Native pnpm v10 frozen lock-only validation for a single registry-only v9 importer.
//! This is not a package installation, full resolution, or security sandbox.
use crate::{
    fs::bounded_read,
    model::*,
    probe::{ensure_scratch, isolated_command, run_bounded, safe_dir, PreparedProbe},
    ResolutionEvidence,
};
use serde_json::{Map, Value as V};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
pub struct PnpmEntry {
    path: PathBuf,
    sha: String,
}
pub struct PnpmSnapshot {
    manifest: V,
    lock: V,
    mhash: String,
    lhash: String,
    pin: Option<String>,
}
impl PnpmEntry {
    pub fn prepare(path: &Path) -> Result<Self, &'static str> {
        if !safe_dir(path)
            || !path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.eq_ignore_ascii_case("pnpm.cjs"))
            || !path
                .parent()
                .and_then(Path::file_name)
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.eq_ignore_ascii_case("dist"))
        {
            return Err("unsupported_pnpm_entry");
        }
        let path = fs::canonicalize(path).map_err(|_| "pnpm_unavailable")?;
        let b = bounded_read(
            path.parent().ok_or("pnpm_unavailable")?,
            &path,
            16 * 1024 * 1024,
        )?;
        if b.len() < 1024 * 1024 {
            return Err("unsupported_pnpm_entry");
        }
        Ok(Self {
            path,
            sha: format!("{:x}", Sha256::digest(b)),
        })
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn sha256(&self) -> &str {
        &self.sha
    }
}
fn name(n: &str) -> bool {
    crate::resolver::name(n)
        && !n.contains("..")
        && !n
            .split('/')
            .any(|s| matches!(s, "__proto__" | "constructor" | "prototype"))
}
fn range(s: &str) -> bool {
    s.len() <= 180 && s.parse::<node_semver::Range>().is_ok()
}
fn version(s: &str) -> bool {
    s.len() <= 100 && semver::Version::parse(s).is_ok()
}
fn base_key(s: &str) -> Option<&str> {
    if s.len() > 1024
        || !s
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"@/._+-()".contains(&b))
    {
        return None;
    }
    let base = s.split('(').next()?;
    let (n, v) = base.rsplit_once('@')?;
    if !name(n) || !version(v) {
        return None;
    }
    // v9 peer suffixes are data only; reject unbalanced or path-like references.
    let mut depth = 0usize;
    for b in s[base.len()..].bytes() {
        if b == b'(' {
            depth += 1;
            if depth > 16 {
                return None;
            }
        } else if b == b')' {
            depth = depth.checked_sub(1)?
        }
    }
    if depth != 0 || s.contains("..") {
        return None;
    }
    Some(base)
}
fn ranges(v: &V) -> bool {
    v.as_object().is_some_and(|o| {
        o.len() <= 5000
            && o.iter()
                .all(|(n, r)| name(n) && r.as_str().is_some_and(range))
    })
}
fn meta(v: &V) -> bool {
    v.as_object().is_some_and(|o| {
        o.len() <= 5000
            && o.iter().all(|(n, r)| {
                name(n)
                    && r.as_object().is_some_and(|m| {
                        m.keys().all(|k| k == "optional")
                            && m.get("optional").is_none_or(V::is_boolean)
                    })
            })
    })
}
fn names(v: &V) -> bool {
    v.as_array()
        .is_some_and(|a| a.len() <= 5000 && a.iter().all(|r| r.as_str().is_some_and(name)))
}
fn valid_integrity(s: &str) -> bool {
    let Some((algo, data)) = s.split_once('-') else {
        return false;
    };
    matches!(algo, "sha512" | "sha384" | "sha256" | "sha1")
        && data.len() <= 128
        && data.len() >= 20
        && data
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b))
}
fn clean_manifest(v: &V) -> Result<(V, Option<String>), &'static str> {
    let o = v.as_object().ok_or("invalid_pnpm_manifest")?;
    let mut out = Map::new();
    let mut pin = None;
    for (k, x) in o {
        let ok = match k.as_str() {
            "name" => x.as_str().is_some_and(name),
            "version" => x.as_str().is_some_and(version),
            "private" => x.is_boolean(),
            "dependencies"
            | "devDependencies"
            | "optionalDependencies"
            | "peerDependencies"
            | "engines" => ranges(x),
            "peerDependenciesMeta" => meta(x),
            "os" | "cpu" | "libc" => crate::resolver::simple_strings(x),
            "packageManager" => {
                let v = x
                    .as_str()
                    .and_then(|v| v.strip_prefix("pnpm@"))
                    .filter(|v| version(v) && v.starts_with("10."))
                    .ok_or("unsupported_pnpm_pin")?;
                pin = Some(v.to_owned());
                true
            }
            // Non-resolution metadata deliberately omitted; project scripts never copied.
            "scripts" | "description" | "license" | "author" | "keywords" | "homepage"
            | "repository" | "bugs" | "main" | "module" | "type" | "files" | "exports"
            | "imports" | "types" | "typings" | "bin" | "readme" | "contributors" | "funding" => {
                continue
            }
            _ => return Err("unsupported_pnpm_manifest"),
        };
        if !ok {
            return Err("unsupported_pnpm_manifest");
        }
        out.insert(k.clone(), x.clone());
    }
    Ok((V::Object(out), pin))
}
fn clean_lock(v: &V) -> Result<V, &'static str> {
    let o = v.as_object().ok_or("unsupported_pnpm_lock")?;
    if o.keys().any(|k| {
        !matches!(
            k.as_str(),
            "lockfileVersion" | "settings" | "importers" | "packages" | "snapshots"
        )
    }) || v["lockfileVersion"].as_str() != Some("9.0")
    {
        return Err("unsupported_pnpm_lock");
    }
    let settings = v["settings"]
        .as_object()
        .ok_or("unsupported_pnpm_settings")?;
    if settings.len() != 2
        || settings.get("autoInstallPeers") != Some(&V::Bool(true))
        || settings.get("excludeLinksFromLockfile") != Some(&V::Bool(false))
    {
        return Err("unsupported_pnpm_settings");
    }
    let im = v["importers"]
        .as_object()
        .filter(|o| o.len() == 1)
        .and_then(|o| o.get("."))
        .and_then(V::as_object)
        .ok_or("unsupported_pnpm_importers")?;
    let empty = Map::new();
    let packages = match v.get("packages") {
        None => &empty,
        Some(x) => x.as_object().ok_or("unsupported_pnpm_lock")?,
    };
    let snaps = match v.get("snapshots") {
        None => &empty,
        Some(x) => x.as_object().ok_or("unsupported_pnpm_lock")?,
    };
    if packages.len() > 5000 || snaps.len() > 5000 {
        return Err("unsupported_pnpm_lock");
    }
    for (k, p) in packages {
        if base_key(k) != Some(k.as_str()) {
            return Err("unsupported_pnpm_package");
        }
        let p = p.as_object().ok_or("unsupported_pnpm_package")?;
        let res = p
            .get("resolution")
            .and_then(V::as_object)
            .filter(|o| o.len() == 1)
            .and_then(|o| o.get("integrity"))
            .and_then(V::as_str)
            .filter(|s| valid_integrity(s));
        if res.is_none() {
            return Err("unsupported_pnpm_resolution");
        }
        for (k, x) in p {
            let ok = match k.as_str() {
                "resolution" => true,
                "engines" | "peerDependencies" => ranges(x),
                "peerDependenciesMeta" => meta(x),
                "os" | "cpu" | "libc" => crate::resolver::simple_strings(x),
                "hasBin" | "requiresBuild" | "optional" => x.is_boolean(),
                "deprecated" => x.as_str().is_some_and(|s| {
                    s.len() <= 200 && !s.chars().any(char::is_control) && !s.contains("://")
                }),
                _ => false,
            };
            if !ok {
                return Err("unsupported_pnpm_package");
            }
        }
    }
    let target = |n: &str, r: &str| -> bool {
        name(n) && r.len() <= 1024 && {
            let key = format!("{n}@{r}");
            base_key(&key).is_some() && snaps.contains_key(&key)
        }
    };
    for (k, x) in snaps {
        if base_key(k).is_none_or(|b| !packages.contains_key(b)) {
            return Err("unsupported_pnpm_snapshot");
        }
        let x = x.as_object().ok_or("unsupported_pnpm_snapshot")?;
        for (k, v) in x {
            let ok = match k.as_str() {
                "dependencies" | "optionalDependencies" => v.as_object().is_some_and(|m| {
                    m.len() <= 5000
                        && m.iter()
                            .all(|(n, r)| r.as_str().is_some_and(|r| target(n, r)))
                }),
                "transitivePeerDependencies" => names(v),
                "optional" => v.is_boolean(),
                _ => false,
            };
            if !ok {
                return Err("unsupported_pnpm_snapshot");
            }
        }
    }
    for (k, v) in im {
        if !matches!(
            k.as_str(),
            "dependencies" | "devDependencies" | "optionalDependencies"
        ) {
            return Err("unsupported_pnpm_importers");
        }
        let v = v
            .as_object()
            .filter(|m| m.len() <= 5000)
            .ok_or("unsupported_pnpm_importers")?;
        for (n, r) in v {
            let r = r
                .as_object()
                .filter(|m| m.len() == 2)
                .ok_or("unsupported_pnpm_importers")?;
            if !r.get("specifier").and_then(V::as_str).is_some_and(range)
                || !r
                    .get("version")
                    .and_then(V::as_str)
                    .is_some_and(|r| target(n, r))
            {
                return Err("unsupported_pnpm_importers");
            }
        }
    }
    Ok(v.clone())
}
impl PnpmSnapshot {
    pub fn prepare(a: &Analysis) -> Result<Self, &'static str> {
        if a.truncated {
            return Err("scan_truncated");
        }
        if a.files.iter().any(|f| {
            matches!(
                f.path.as_str(),
                "package-lock.json"
                    | "npm-shrinkwrap.json"
                    | "yarn.lock"
                    | "bun.lock"
                    | "bun.lockb"
                    | "pnpm-workspace.yaml"
            )
        }) || a
            .issues
            .iter()
            .any(|i| i.module == "." && i.code == "external_config")
        {
            return Err("manager_or_config_review");
        }
        let root = PathBuf::from(&a.root);
        for n in [
            ".pnpmfile.cjs",
            ".pnpmfile.mjs",
            ".npmrc",
            "pnpm-workspace.yaml",
        ] {
            if fs::symlink_metadata(root.join(n)).is_ok() {
                return Err("manager_or_config_review");
            }
        }
        let read = |n: &str, is_yaml: bool| -> Result<(V, String), &'static str> {
            let expected = a
                .files
                .iter()
                .find(|f| f.path == n && f.status == "parsed")
                .and_then(|f| f.sha256.as_ref())
                .ok_or("missing_lock_or_manifest")?;
            let b = bounded_read(&root, &root.join(n), 8 * 1024 * 1024)?;
            let hash = format!("{:x}", Sha256::digest(&b));
            if &hash != expected {
                return Err("snapshot_changed");
            }
            let s = std::str::from_utf8(&b)
                .map_err(|_| "snapshot_encoding")?
                .trim_start_matches('\u{feff}');
            let v = if is_yaml {
                crate::manifests::yaml(s)
            } else {
                crate::manifests::json(s)
            }
            .map_err(|_| "snapshot_invalid")?;
            Ok((v, hash))
        };
        let (m, mhash) = read("package.json", false)?;
        let (l, lhash) = read("pnpm-lock.yaml", true)?;
        let (manifest, pin) = clean_manifest(&m)?;
        let lock = clean_lock(&l)?;
        Ok(Self {
            manifest,
            lock,
            mhash,
            lhash,
            pin,
        })
    }
    pub fn manifest_sha256(&self) -> &str {
        &self.mhash
    }
    pub fn lock_sha256(&self) -> &str {
        &self.lhash
    }
    pub fn run(self, node: PreparedProbe, pnpm: PnpmEntry, scratch: &Path) -> ResolutionEvidence {
        let started = Instant::now();
        let mut manager_version = None;
        let result = self.execute(&node, &pnpm, scratch, &mut manager_version);
        let (status,explanation)=match result{
   Ok(())=>("native_pnpm_frozen_lock_passed","Native pnpm v10 frozen lock-only check passed on a bounded registry-only single-importer v9 snapshot. No package payload, installation, workspace, full native re-resolution or runtime compatibility verified."),
   Err("nonzero_exit")=>("native_review","Native pnpm rejected the frozen snapshot. Review manifest and lock consistency; no installation readiness claim."),
   Err(e)=>(e,"Native pnpm validation could not complete; no readiness claim.")
  };
        ResolutionEvidence {
            status: status.into(),
            manager: "pnpm".into(),
            runtime_sha256: node.sha256().into(),
            manager_sha256: Some(pnpm.sha256().into()),
            manager_version,
            workspace_sha256: None,
            workspace_count: 0,
            manifest_sha256: self.mhash,
            lock_sha256: self.lhash,
            metadata_sha256: None,
            metadata_count: 0,
            elapsed_ms: started.elapsed().as_millis() as u64,
            explanation: explanation.into(),
            native_edges: Vec::new(),
        }
    }
    fn execute(
        &self,
        node: &PreparedProbe,
        pnpm: &PnpmEntry,
        scratch: &Path,
        manager_version: &mut Option<String>,
    ) -> Result<(), &'static str> {
        if node.mode() != "clean"
            || !node
                .path()
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.eq_ignore_ascii_case("node.exe"))
        {
            return Err("invalid_runtime");
        }
        if PnpmEntry::prepare(pnpm.path())?.sha != pnpm.sha {
            return Err("manager_changed");
        }
        ensure_scratch(scratch)?;
        // Do not inherit a workspace/config from scratch ancestors.
        for dir in scratch.ancestors() {
            for n in [
                ".npmrc",
                "pnpm-workspace.yaml",
                ".pnpmfile.cjs",
                ".pnpmfile.mjs",
            ] {
                if fs::symlink_metadata(dir.join(n)).is_ok() {
                    return Err("scratch_config_review");
                }
            }
        }
        let work = scratch.join(format!(
            "pnpm-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|_| "clock")?
                .as_nanos()
        ));
        fs::create_dir(&work).map_err(|_| "scratch_failed")?;
        let result = (|| {
            fs::write(
                work.join("package.json"),
                serde_json::to_vec(&self.manifest).map_err(|_| "snapshot_invalid")?,
            )
            .map_err(|_| "scratch_failed")?;
            // JSON is valid YAML, produced solely from validated values.
            fs::write(
                work.join("pnpm-lock.yaml"),
                serde_json::to_vec(&self.lock).map_err(|_| "snapshot_invalid")?,
            )
            .map_err(|_| "scratch_failed")?;
            fs::write(work.join("empty.npmrc"), "").map_err(|_| "scratch_failed")?;
            let cmd = |args: &[&str]| {
                let mut c = isolated_command(node.path(), &work)?;
                c.arg(pnpm.path())
                    .args(args)
                    .env("CI", "true")
                    .env("PNPM_HOME", work.join("pnpm-home"))
                    .env("XDG_CONFIG_HOME", work.join("config"))
                    .env("XDG_CACHE_HOME", work.join("cache"))
                    .env("XDG_DATA_HOME", work.join("data"))
                    .env("XDG_STATE_HOME", work.join("state"))
                    .env("npm_config_userconfig", work.join("empty.npmrc"))
                    .env("npm_config_globalconfig", work.join("empty.npmrc"))
                    .env("npm_config_manage_package_manager_versions", "false")
                    .env("npm_config_ignore_pnpmfile", "true")
                    .env("npm_config_ignore_scripts", "true")
                    .env("npm_config_offline", "true")
                    .env("npm_config_registry", "https://registry.npmjs.org/");
                run_bounded(c, &work, Duration::from_secs(25))
            };
            let (out, err) = cmd(&["--version"])?;
            let v = out.trim();
            if !err.trim().is_empty() || !version(v) || !v.starts_with("10.") {
                return Err("unsupported_pnpm_version");
            }
            if self.pin.as_deref().is_some_and(|p| p != v) {
                return Err("manager_pin_mismatch");
            }
            *manager_version = Some(v.into());
            for n in ["stdout.txt", "stderr.txt"] {
                fs::remove_file(work.join(n)).map_err(|_| "scratch_failed")?
            }
            cmd(&[
                "install",
                "--lockfile-only",
                "--offline",
                "--frozen-lockfile",
                "--ignore-scripts",
                "--ignore-pnpmfile",
                "--config.manage-package-manager-versions=false",
                "--config.auto-install-peers=true",
                "--config.exclude-links-from-lockfile=false",
                "--store-dir",
                "store",
                "--reporter=append-only",
            ])?;
            if work.join("node_modules").exists() {
                return Err("unexpected_install_artifact");
            }
            Ok(())
        })();
        for n in [
            "package.json",
            "pnpm-lock.yaml",
            "empty.npmrc",
            "stdout.txt",
            "stderr.txt",
        ] {
            let _ = fs::remove_file(work.join(n));
        }
        let _ = fs::remove_dir(&work);
        result
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scope_rejects_remote_and_workspace() {
        assert!(clean_manifest(
            &serde_json::json!({"dependencies":{"a":"git+https://evil.invalid/a"} })
        )
        .is_err());
        assert!(clean_manifest(&serde_json::json!({"pnpm":{"overrides":{"a":"1"}}})).is_err());
        let (m,p)=clean_manifest(&serde_json::json!({"name":"fixture","packageManager":"pnpm@10.28.0","scripts":{"install":"SECRET"}})).unwrap();
        assert_eq!(p.as_deref(), Some("10.28.0"));
        assert!(!m.to_string().contains("SECRET"));
        assert!(clean_lock(&serde_json::json!({"lockfileVersion":"9.0","settings":{"autoInstallPeers":true,"excludeLinksFromLockfile":false},"importers":{".":{},"other":{}}})).is_err());
    }
}
