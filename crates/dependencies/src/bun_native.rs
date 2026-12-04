//! Native Bun text lock v2 frozen offline dry-run on a registry-only snapshot.
use crate::{
    fs::bounded_read,
    model::*,
    probe::{ensure_scratch, isolated_command, run_bounded, PreparedProbe},
    ResolutionEvidence,
};
use serde_json::Value as V;
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
pub struct BunSnapshot {
    manifest: V,
    lock: V,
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
fn ver(s: &str) -> bool {
    s.len() <= 100 && semver::Version::parse(s).is_ok()
}
fn ranges(v: &V) -> bool {
    v.as_object().is_some_and(|o| {
        o.len() <= 5000
            && o.iter()
                .all(|(n, r)| name(n) && r.as_str().is_some_and(range))
    })
}
fn integrity(s: &str) -> bool {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let Some((a, b)) = s.split_once('-') else {
        return false;
    };
    let expected = match a {
        "sha512" => 64,
        "sha384" => 48,
        "sha256" => 32,
        "sha1" => 20,
        _ => return false,
    };
    b.len() <= 128 && STANDARD.decode(b).is_ok_and(|b| b.len() == expected)
}
fn package_path(s: &str) -> Option<&str> {
    if s.len() > 512 {
        return None;
    }
    let mut it = s.split('/');
    let mut count = 0;
    let mut last = "";
    while let Some(n) = it.next() {
        count += 1;
        if count > 32 {
            return None;
        }
        if n.starts_with('@') {
            let p = it.next()?;
            if !name(&format!("{n}/{p}")) {
                return None;
            }
            // Scoped final names can be recovered by slicing the original path.
            let len = n.len() + 1 + p.len();
            let tail = it.clone().map(|p| p.len() + 1).sum::<usize>();
            last = &s[s.len() - tail - len..s.len() - tail];
        } else {
            if !name(n) {
                return None;
            }
            last = n;
        }
    }
    (!last.is_empty()).then_some(last)
}
fn clean_manifest(v: &V) -> Result<(V, Option<String>), &'static str> {
    let mut v = v.clone();
    let o = v.as_object_mut().ok_or("unsupported_bun_manifest")?;
    let pin = match o.remove("packageManager") {
        Some(v) => Some(
            v.as_str()
                .and_then(|s| s.strip_prefix("bun@"))
                .filter(|v| ver(v) && v.starts_with("1."))
                .ok_or("unsupported_bun_pin")?
                .to_owned(),
        ),
        None => None,
    };
    let (mut m, _) =
        crate::yarn_native::clean_manifest(&v).map_err(|_| "unsupported_bun_manifest")?;
    if let Some(p) = &pin {
        m["packageManager"] = V::String(format!("bun@{p}"))
    }
    Ok((m, pin))
}
fn check_lock(v: &V, manifest: &V) -> Result<(), &'static str> {
    let root = v
        .as_object()
        .filter(|o| {
            o.keys().all(|k| {
                matches!(
                    k.as_str(),
                    "lockfileVersion" | "configVersion" | "workspaces" | "packages"
                )
            })
        })
        .ok_or("unsupported_bun_lock")?;
    if root.get("lockfileVersion").and_then(V::as_u64) != Some(2)
        || root.get("configVersion").and_then(V::as_u64) != Some(1)
    {
        return Err("unsupported_bun_lock");
    }
    let ws = v["workspaces"]
        .as_object()
        .filter(|o| o.len() == 1)
        .and_then(|o| o.get(""))
        .and_then(V::as_object)
        .ok_or("unsupported_bun_workspace")?;
    if ws.get("name").and_then(V::as_str) != manifest["name"].as_str() {
        return Err("unsupported_bun_workspace");
    }
    for (k, x) in ws {
        if !match k.as_str() {
            "name" => x.as_str().is_some_and(name),
            "dependencies" | "devDependencies" | "optionalDependencies" | "peerDependencies" => {
                ranges(x)
            }
            _ => false,
        } {
            return Err("unsupported_bun_workspace");
        }
    }
    let p = v["packages"]
        .as_object()
        .filter(|o| !o.is_empty() && o.len() <= 5000)
        .ok_or("unsupported_bun_packages")?;
    for (k, x) in p {
        let n = package_path(k).ok_or("unsupported_bun_package")?;
        let x = x
            .as_array()
            .filter(|a| a.len() == 4)
            .ok_or("unsupported_bun_package")?;
        let (n2, v) = x[0]
            .as_str()
            .and_then(|s| s.rsplit_once('@'))
            .ok_or("unsupported_bun_package")?;
        if n != n2 || !ver(v) || x[1].as_str() != Some("") || !x[3].as_str().is_some_and(integrity)
        {
            return Err("unsupported_bun_resolution");
        }
        let meta = x[2].as_object().ok_or("unsupported_bun_metadata")?;
        for (k, v) in meta {
            let ok = match k.as_str() {
                "dependencies" | "optionalDependencies" | "peerDependencies" => ranges(v),
                "os" | "cpu" | "libc" => crate::resolver::simple_strings(v),
                "peerDependenciesMeta" => v.as_object().is_some_and(|o| {
                    o.len() <= 5000
                        && o.iter().all(|(n, v)| {
                            name(n)
                                && v.as_object()
                                    .is_some_and(|m| m.len() == 1 && m["optional"].is_boolean())
                        })
                }),
                _ => false,
            };
            if !ok {
                return Err("unsupported_bun_metadata");
            }
        }
    }
    Ok(())
}
impl BunSnapshot {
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
                    | "yarn.lock"
                    | "bun.lockb"
                    | "pnpm-workspace.yaml"
            )
        }) {
            return Err("manager_or_config_review");
        }
        let root = PathBuf::from(&a.root);
        for n in [
            "bunfig.toml",
            ".npmrc",
            ".env",
            ".env.local",
            ".env.development",
            ".env.production",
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
        let (l, lhash) = read("bun.lock")?;
        let m = crate::manifests::json(std::str::from_utf8(&m).map_err(|_| "snapshot_encoding")?)
            .map_err(|_| "snapshot_invalid")?;
        let (manifest, pin) = clean_manifest(&m)?;
        let normalized =
            crate::extra_formats::jsonc(std::str::from_utf8(&l).map_err(|_| "snapshot_encoding")?)
                .ok_or("snapshot_invalid")?;
        let lock = crate::manifests::json(&normalized).map_err(|_| "snapshot_invalid")?;
        check_lock(&lock, &manifest)?;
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
    pub fn run(self, bun: PreparedProbe, scratch: &Path) -> ResolutionEvidence {
        let start = Instant::now();
        let mut manager_version = None;
        let result = self.execute(&bun, scratch, &mut manager_version);
        let(status,explanation)=match result{
   Ok(())=>("native_bun_frozen_lock_passed","Bun v1 frozen offline dry-run passed on a registry-only single-root text lock v2 snapshot. No packages installed or executed; not package payload integrity or full runtime readiness."),
   Err("nonzero_exit")|Err("lock_changed")=>("native_review","Bun could not verify unchanged lock offline. Review manifest, lock and cache consistency."),
   Err(e)=>(e,"Native Bun validation did not complete; no readiness claim.")
  };
        ResolutionEvidence {
            status: status.into(),
            manager: "bun".into(),
            runtime_sha256: bun.sha256().into(),
            manager_sha256: None,
            manager_version,
            workspace_sha256: None,
            workspace_count: 0,
            manifest_sha256: self.mhash,
            lock_sha256: self.lhash,
            metadata_sha256: None,
            metadata_count: 0,
            elapsed_ms: start.elapsed().as_millis() as u64,
            explanation: explanation.into(),
            native_edges: vec![],
        }
    }
    fn execute(
        &self,
        bun: &PreparedProbe,
        scratch: &Path,
        manager_version: &mut Option<String>,
    ) -> Result<(), &'static str> {
        if bun.mode() != "clean"
            || !bun
                .path()
                .file_name()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.eq_ignore_ascii_case("bun.exe"))
        {
            return Err("invalid_runtime");
        }
        ensure_scratch(scratch)?;
        for d in scratch.ancestors() {
            for n in [
                "bunfig.toml",
                ".npmrc",
                ".env",
                ".env.local",
                ".env.development",
                ".env.production",
            ] {
                if fs::symlink_metadata(d.join(n)).is_ok() {
                    return Err("scratch_config_review");
                }
            }
        }
        let work = scratch.join(format!(
            "bun-{}-{}",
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
            fs::write(
                work.join("bun.lock"),
                serde_json::to_vec_pretty(&self.lock).map_err(|_| "snapshot_invalid")?,
            )
            .map_err(|_| "scratch_failed")?;
            let cmd = |args: &[&str]| {
                let mut c = isolated_command(bun.path(), &work)?;
                c.args(args)
                    .env("CI", "true")
                    .env("BUN_INSTALL_CACHE_DIR", work.join("cache"))
                    .env("BUN_NO_TELEMETRY", "1")
                    .env("DO_NOT_TRACK", "1");
                run_bounded(c, &work, Duration::from_secs(25))
            };
            let (out, err) = cmd(&["--version"])?;
            let v = out.trim();
            if !err.trim().is_empty() || !ver(v) || !v.starts_with("1.") {
                return Err("unsupported_bun_version");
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
                "--dry-run",
                "--offline",
                "--frozen-lockfile",
                "--ignore-scripts",
            ])?;
            if work.join("node_modules").exists() {
                return Err("unexpected_install_artifact");
            }
            let b = bounded_read(
                &fs::canonicalize(&work).map_err(|_| "scratch_failed")?,
                &work.join("bun.lock"),
                8 * 1024 * 1024,
            )?;
            let text = crate::extra_formats::jsonc(
                std::str::from_utf8(&b).map_err(|_| "snapshot_encoding")?,
            )
            .ok_or("snapshot_invalid")?;
            if crate::manifests::json(&text).map_err(|_| "snapshot_invalid")? != self.lock {
                return Err("lock_changed");
            }
            Ok(())
        })();
        for n in ["package.json", "bun.lock", "stdout.txt", "stderr.txt"] {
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
    fn bun_path_and_manifest_scope() {
        assert_eq!(
            package_path("@scope/parent/@other/child"),
            Some("@other/child")
        );
        assert_eq!(package_path("@scope/parent/child"), Some("child"));
        assert_eq!(package_path("parent/@scope/child"), Some("@scope/child"));
        assert!(package_path("../escape").is_none());
        assert!(clean_manifest(
            &serde_json::json!({"name":"app","dependencies":{"a":"file:../x"}})
        )
        .is_err());
    }
}
