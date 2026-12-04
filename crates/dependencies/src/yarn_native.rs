//! Yarn Berry v4 offline lock regeneration comparison in disposable scratch.
//! This checks lock consistency, not package payloads or installation readiness.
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
pub struct YarnEntry {
    path: PathBuf,
    sha: String,
    bytes: Vec<u8>,
}
impl YarnEntry {
    pub fn prepare(path: &Path) -> Result<Self, &'static str> {
        if !safe_dir(path)
            || !path.file_name().and_then(|x| x.to_str()).is_some_and(|n| {
                n == "yarn.js" || n == "yarn.cjs" || n.starts_with("yarn-") && n.ends_with(".cjs")
            })
        {
            return Err("unsupported_yarn_bundle");
        }
        let path = fs::canonicalize(path).map_err(|_| "yarn_unavailable")?;
        let bytes = bounded_read(
            path.parent().ok_or("yarn_unavailable")?,
            &path,
            16 * 1024 * 1024,
        )?;
        if bytes.len() < 1024 * 1024 {
            return Err("unsupported_yarn_bundle");
        }
        Ok(Self {
            path,
            sha: format!("{:x}", Sha256::digest(&bytes)),
            bytes,
        })
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn sha256(&self) -> &str {
        &self.sha
    }
}
pub struct YarnSnapshot {
    manifest: V,
    lock: V,
    lock_bytes: Vec<u8>,
    mhash: String,
    lhash: String,
    pin: Option<String>,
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
    s.len() <= 80 && semver::Version::parse(s).is_ok()
}
fn ranges(x: &V, protocol: bool) -> bool {
    x.as_object().is_some_and(|o| {
        o.len() <= 5000
            && o.iter().all(|(n, r)| {
                name(n)
                    && r.as_str().is_some_and(|r| {
                        range(if protocol {
                            r.strip_prefix("npm:").unwrap_or(r)
                        } else {
                            r
                        })
                    })
            })
    })
}
pub(crate) fn clean_manifest(v: &V) -> Result<(V, Option<String>), &'static str> {
    let o = v.as_object().ok_or("unsupported_yarn_manifest")?;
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
            | "engines" => ranges(x, false),
            "os" | "cpu" | "libc" => crate::resolver::simple_strings(x),
            "packageManager" => {
                let p = x
                    .as_str()
                    .and_then(|v| v.strip_prefix("yarn@"))
                    .filter(|v| version(v) && v.starts_with("4."))
                    .ok_or("unsupported_yarn_pin")?;
                pin = Some(p.into());
                true
            }
            "scripts" | "description" | "license" | "author" | "keywords" | "homepage"
            | "repository" | "bugs" | "main" | "module" | "type" | "files" | "exports"
            | "imports" | "types" | "typings" | "bin" | "readme" | "contributors" | "funding" => {
                continue
            }
            _ => false,
        };
        if !ok {
            return Err("unsupported_yarn_manifest");
        }
        out.insert(k.clone(), x.clone());
    }
    if !out.contains_key("name") {
        return Err("unsupported_yarn_manifest");
    }
    Ok((V::Object(out), pin))
}
fn descriptor(s: &str) -> Option<(&str, &str)> {
    let (n, r) = s.split_once("@npm:")?;
    if !name(n) || !range(r) {
        return None;
    }
    Some((n, r))
}
fn checksum(s: &str) -> bool {
    let Some((key, digest)) = s.split_once('/') else {
        return false;
    };
    key.len() <= 12
        && !key.is_empty()
        && key.bytes().all(|b| b.is_ascii_hexdigit())
        && digest.len() == 128
        && digest.bytes().all(|b| b.is_ascii_hexdigit())
}
fn clean_lock(v: &V, manifest: &V) -> Result<(), &'static str> {
    let o = v
        .as_object()
        .filter(|x| x.len() <= 5001)
        .ok_or("unsupported_yarn_lock")?;
    let meta = v["__metadata"]
        .as_object()
        .filter(|x| x.len() == 2)
        .ok_or("unsupported_yarn_lock")?;
    if meta.get("version").and_then(V::as_u64) != Some(8)
        || !meta.get("cacheKey").and_then(V::as_str).is_some_and(|s| {
            !s.is_empty() && s.len() <= 12 && s.bytes().all(|b| b.is_ascii_hexdigit())
        })
    {
        return Err("unsupported_yarn_lock");
    }
    let root = format!(
        "{}@workspace:.",
        manifest["name"]
            .as_str()
            .ok_or("unsupported_yarn_manifest")?
    );
    if !o.contains_key(&root) {
        return Err("unsupported_yarn_root");
    }
    for (k, x) in o {
        if k == "__metadata" {
            continue;
        }
        let x = x.as_object().ok_or("unsupported_yarn_lock")?;
        let is_root = k == &root;
        if is_root {
            if x.get("resolution").and_then(V::as_str) != Some(&root)
                || x.get("version").and_then(V::as_str) != Some("0.0.0-use.local")
                || x.get("linkType").and_then(V::as_str) != Some("soft")
            {
                return Err("unsupported_yarn_root");
            }
        } else {
            if k.len() > 1024 {
                return Err("unsupported_yarn_descriptor");
            }
            let mut descriptors = k.split(", ");
            let (n, _) = descriptors
                .next()
                .and_then(descriptor)
                .ok_or("unsupported_yarn_descriptor")?;
            if !descriptors.all(|s| descriptor(s).is_some_and(|(other, _)| other == n)) {
                return Err("unsupported_yarn_descriptor");
            }
            let ver = x
                .get("version")
                .and_then(V::as_str)
                .filter(|s| version(s))
                .ok_or("unsupported_yarn_version")?;
            if x.get("resolution").and_then(V::as_str) != Some(format!("{n}@npm:{ver}").as_str())
                || x.get("linkType").and_then(V::as_str) != Some("hard")
                || !x.get("checksum").and_then(V::as_str).is_some_and(checksum)
            {
                return Err("unsupported_yarn_resolution");
            }
        }
        for (k, x) in x {
            let ok = match k.as_str() {
                "version" | "resolution" | "linkType" => true,
                "languageName" => x.as_str() == Some(if is_root { "unknown" } else { "node" }),
                "checksum" => !is_root && x.as_str().is_some_and(checksum),
                "dependencies" | "peerDependencies" => ranges(x, true),
                "conditions" => x.as_str().is_some_and(|s| {
                    s.len() <= 200
                        && s.bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b" _-!&|=()".contains(&b))
                }),
                // Additional protocols, patches, aliases, plugins, bin paths and dependency metadata are not copied.
                _ => false,
            };
            if !ok {
                return Err("unsupported_yarn_lock");
            }
        }
    }
    Ok(())
}
impl YarnSnapshot {
    pub fn prepare(a: &Analysis) -> Result<Self, &'static str> {
        if a.truncated {
            return Err("scan_truncated");
        }
        if a.files.iter().any(|f| {
            matches!(
                f.path.as_str(),
                "package-lock.json"
                    | "npm-shrinkwrap.json"
                    | "pnpm-lock.yaml"
                    | "bun.lock"
                    | "bun.lockb"
                    | "pnpm-workspace.yaml"
            )
        }) {
            return Err("manager_or_config_review");
        }
        let root = PathBuf::from(&a.root);
        for n in [
            ".yarnrc",
            ".yarnrc.yml",
            ".npmrc",
            ".yarn",
            ".pnp.cjs",
            ".pnp.loader.mjs",
        ] {
            if fs::symlink_metadata(root.join(n)).is_ok() {
                return Err("manager_or_config_review");
            }
        }
        let read = |n: &str| -> Result<(Vec<u8>, String), &'static str> {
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
            Ok((b, hash))
        };
        let (m, mhash) = read("package.json")?;
        let (lock_bytes, lhash) = read("yarn.lock")?;
        let m = crate::manifests::json(
            std::str::from_utf8(&m)
                .map_err(|_| "snapshot_encoding")?
                .trim_start_matches('\u{feff}'),
        )
        .map_err(|_| "snapshot_invalid")?;
        let (manifest, pin) = clean_manifest(&m)?;
        let lock = crate::manifests::yaml(
            std::str::from_utf8(&lock_bytes).map_err(|_| "snapshot_encoding")?,
        )
        .map_err(|_| "snapshot_invalid")?;
        clean_lock(&lock, &manifest)?;
        Ok(Self {
            manifest,
            lock,
            lock_bytes,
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
    pub fn run(self, node: PreparedProbe, yarn: YarnEntry, scratch: &Path) -> ResolutionEvidence {
        let t = Instant::now();
        let mut manager_version = None;
        let result = self.execute(&node, &yarn, scratch, &mut manager_version);
        let(status,explanation)=match result{
   Ok(())=>("native_yarn_lock_passed","Yarn v4 regenerated an equivalent v8 registry-only single-root lock in isolated offline update-lockfile mode. No payload integrity, workspace or installed runtime readiness verified."),
   Err("nonzero_exit")|Err("lock_changed")=>("native_review","Yarn could not confirm the unchanged lock offline. Stale metadata, unavailable cache, or unsupported resolution may require review."),
   Err(e)=>(e,"Yarn validation did not complete; no readiness claim.")
  };
        ResolutionEvidence {
            status: status.into(),
            manager: "yarn".into(),
            runtime_sha256: node.sha256().into(),
            manager_sha256: Some(yarn.sha256().into()),
            manager_version,
            workspace_sha256: None,
            workspace_count: 0,
            manifest_sha256: self.mhash,
            lock_sha256: self.lhash,
            metadata_sha256: None,
            metadata_count: 0,
            elapsed_ms: t.elapsed().as_millis() as u64,
            explanation: explanation.into(),
            native_edges: Vec::new(),
        }
    }
    fn execute(
        &self,
        node: &PreparedProbe,
        yarn: &YarnEntry,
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
        ensure_scratch(scratch)?;
        for dir in scratch.ancestors() {
            for n in [".yarnrc", ".yarnrc.yml", ".npmrc"] {
                if fs::symlink_metadata(dir.join(n)).is_ok() {
                    return Err("scratch_config_review");
                }
            }
        }
        let work = scratch.join(format!(
            "yarn-{}-{}",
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
            fs::write(work.join("yarn.lock"), &self.lock_bytes).map_err(|_| "scratch_failed")?;
            fs::write(work.join("manager.cjs"), &yarn.bytes).map_err(|_| "scratch_failed")?;
            let cmd = |args: &[&str]| {
                let mut c = isolated_command(node.path(), &work)?;
                c.arg(work.join("manager.cjs"))
                    .args(args)
                    .env("CI", "true")
                    .env("YARN_ENABLE_NETWORK", "0")
                    .env("YARN_ENABLE_SCRIPTS", "0")
                    .env("YARN_IGNORE_PATH", "1")
                    .env("YARN_ENABLE_TELEMETRY", "0")
                    .env("YARN_ENABLE_GLOBAL_CACHE", "0")
                    .env("YARN_ENABLE_IMMUTABLE_INSTALLS", "0")
                    .env("YARN_GLOBAL_FOLDER", work.join("global"))
                    .env("YARN_CACHE_FOLDER", work.join("cache"))
                    .env("YARN_ENABLE_COLORS", "0");
                run_bounded(c, &work, Duration::from_secs(25))
            };
            let (out, err) = cmd(&["--version"])?;
            let v = out.trim();
            if !err.trim().is_empty() || !version(v) || !v.starts_with("4.") {
                return Err("unsupported_yarn_version");
            }
            if self.pin.as_deref().is_some_and(|p| p != v) {
                return Err("manager_pin_mismatch");
            }
            *manager_version = Some(v.into());
            for n in ["stdout.txt", "stderr.txt"] {
                fs::remove_file(work.join(n)).map_err(|_| "scratch_failed")?
            }
            cmd(&["install", "--mode=update-lockfile"])?;
            if work.join("node_modules").exists() || work.join(".pnp.cjs").exists() {
                return Err("unexpected_install_artifact");
            }
            let canonical = fs::canonicalize(&work).map_err(|_| "scratch_failed")?;
            let b = bounded_read(&canonical, &work.join("yarn.lock"), 8 * 1024 * 1024)?;
            let v =
                crate::manifests::yaml(std::str::from_utf8(&b).map_err(|_| "snapshot_encoding")?)
                    .map_err(|_| "snapshot_invalid")?;
            if v != self.lock {
                return Err("lock_changed");
            }
            Ok(())
        })();
        for n in [
            "package.json",
            "yarn.lock",
            "manager.cjs",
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
    fn rejects_custom_sources_and_scripts() {
        let (m, _) =
            clean_manifest(&serde_json::json!({"name":"app","scripts":{"install":"secret"}}))
                .unwrap();
        assert!(!m.to_string().contains("secret"));
        assert!(clean_manifest(
            &serde_json::json!({"name":"app","dependencies":{"a":"https://private.invalid"}})
        )
        .is_err());
        assert!(clean_lock(&serde_json::json!({"__metadata":{"version":8,"cacheKey":"10c0"},"app@workspace:.":{"version":"0.0.0-use.local","resolution":"app@workspace:.","linkType":"soft","languageName":"unknown"},"a@patch:evil":{"version":"1.0.0"}}),&m).is_err());
    }
}
