//! Scoped native Composer validation. No project code, autoloader, repository, or package install.
use crate::{
    fs::bounded_read,
    model::*,
    probe::{isolated_command, run_bounded, safe_dir, PreparedProbe},
    ResolutionEvidence,
};
use serde_json::{Map, Value as V};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

pub struct ComposerSnapshot {
    manifest: V,
    lock: V,
    manifest_sha256: String,
    lock_sha256: String,
}
pub struct ComposerPhar {
    bytes: Vec<u8>,
    sha256: String,
    path: PathBuf,
}
impl ComposerPhar {
    pub fn prepare(path: &Path) -> Result<Self, &'static str> {
        if !safe_dir(path)
            || !path
                .file_name()
                .and_then(|x| x.to_str())
                .is_some_and(|x| x.eq_ignore_ascii_case("composer.phar"))
        {
            return Err("unsupported_composer_path");
        }
        let p = fs::canonicalize(path).map_err(|_| "composer_unavailable")?;
        let bytes = bounded_read(
            p.parent().ok_or("composer_unavailable")?,
            &p,
            16 * 1024 * 1024,
        )?;
        if bytes.len() < 1024 {
            return Err("invalid_composer_phar");
        }
        let sha256 = format!("{:x}", Sha256::digest(&bytes));
        Ok(Self {
            bytes,
            sha256,
            path: p,
        })
    }
    pub fn sha256(&self) -> &str {
        &self.sha256
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
}
fn token(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 180
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-+/".contains(&b))
        && !s.contains("..")
        && !s.starts_with(['.', '/'])
}
fn range(s: &str) -> bool {
    !s.is_empty() && s.len() <= 180 && safe_constraint(s) == s && !s.starts_with('(')
}
fn dependency_map(v: &V) -> bool {
    v.as_object().is_some_and(|m| {
        m.len() <= 5000
            && m.iter()
                .all(|(k, v)| token(k) && v.as_str().is_some_and(range))
    })
}
fn field(
    o: &mut Map<String, V>,
    m: &Map<String, V>,
    k: &str,
    valid: impl FnOnce(&V) -> bool,
) -> Result<(), &'static str> {
    if let Some(v) = m.get(k) {
        if !valid(v) {
            return Err("unsupported_composer_metadata");
        }
        o.insert(k.into(), v.clone());
    }
    Ok(())
}
fn clean_manifest(v: &V) -> Result<V, &'static str> {
    let m = v.as_object().ok_or("invalid_composer_manifest")?;
    // Preserve dependency-relevant values and original inner object order for native content-hash verification.
    // No executable scripts, autoload or installer configuration is copied.
    let mut out = Map::new();
    for k in ["name", "version", "type", "license", "description"] {
        if let Some(v) = m.get(k) {
            if k == "name" || k == "version" || k == "type" {
                if !v.as_str().is_some_and(token) {
                    return Err("unsupported_composer_metadata");
                }
                out.insert(k.into(), v.clone());
            }
        }
    }
    out.insert(
        "description".into(),
        V::from("DevUnison bounded lock validation snapshot"),
    );
    out.insert("license".into(), V::from("proprietary"));
    for k in ["require", "require-dev", "conflict", "replace", "provide"] {
        field(&mut out, m, k, dependency_map)?;
    }
    field(&mut out, m, "minimum-stability", |v| {
        v.as_str()
            .is_some_and(|s| ["stable", "RC", "beta", "alpha", "dev"].contains(&s))
    })?;
    field(&mut out, m, "prefer-stable", V::is_boolean)?;
    field(&mut out, m, "repositories", |v| {
        v.as_array().is_some_and(|a| {
            a.len() == 1
                && a[0].as_object().is_some_and(|o| {
                    o.len() == 1 && o.get("packagist.org") == Some(&V::Bool(false))
                })
        })
    })?;
    field(&mut out, m, "extra", |v| {
        v.as_object().is_some_and(|o| {
            o.is_empty()
                || o.len() == 1
                    && o.get("laravel").and_then(V::as_object).is_some_and(|l| {
                        l.len() == 1
                            && l.get("dont-discover")
                                .and_then(V::as_array)
                                .is_some_and(|a| {
                                    a.len() <= 100
                                        && a.iter().all(|s| {
                                            s.as_str().is_some_and(|s| s == "*" || token(s))
                                        })
                                })
                    })
        })
    })?;
    if let Some(config) = m.get("config") {
        let cfg = config.as_object().ok_or("unsupported_composer_config")?;
        if cfg.keys().any(|k| {
            !matches!(
                k.as_str(),
                "optimize-autoloader" | "preferred-install" | "sort-packages" | "allow-plugins"
            )
        }) {
            return Err("unsupported_composer_config");
        }
    }
    // A non-library project type is kept, not simulated as a different type.
    Ok(V::Object(out))
}
fn clean_lock(v: &V) -> Result<V, &'static str> {
    let m = v.as_object().ok_or("invalid_composer_lock")?;
    let mut out = Map::new();
    let h = m
        .get("content-hash")
        .and_then(V::as_str)
        .filter(|s| s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("unsupported_composer_lock")?;
    out.insert("content-hash".into(), V::from(h));
    let mut names = std::collections::BTreeSet::new();
    for k in ["packages", "packages-dev"] {
        let rows = m
            .get(k)
            .and_then(V::as_array)
            .filter(|a| a.len() <= 5000)
            .ok_or("unsupported_composer_lock")?;
        let mut result = vec![];
        for row in rows {
            let obj = row.as_object().ok_or("invalid_composer_lock")?;
            let name = obj
                .get("name")
                .and_then(V::as_str)
                .filter(|s| token(s) && s.contains('/'))
                .ok_or("invalid_composer_lock")?;
            if !names.insert(name.to_ascii_lowercase()) {
                return Err("duplicate_composer_package");
            }
            let version = obj
                .get("version")
                .and_then(V::as_str)
                .filter(|s| {
                    token(s) && !s.starts_with("dev-") && !s.ends_with("-dev") && !s.contains('/')
                })
                .ok_or("unsupported_composer_version")?;
            let mut p = Map::new();
            p.insert("name".into(), V::from(name));
            p.insert("version".into(), V::from(version));
            field(&mut p, obj, "type", |v| v.as_str().is_some_and(token))?;
            for key in ["require", "conflict", "replace", "provide"] {
                field(&mut p, obj, key, dependency_map)?;
            }
            // URL/source/dist, bin, autoload, scripts and arbitrary extra metadata are never copied.
            result.push(V::Object(p));
        }
        out.insert(k.into(), V::Array(result));
    }
    field(&mut out, m, "aliases", |v| {
        v.as_array().is_some_and(|a| a.is_empty())
    })?;
    field(&mut out, m, "minimum-stability", |v| {
        v.as_str().is_some_and(token)
    })?;
    for k in ["prefer-stable", "prefer-lowest"] {
        field(&mut out, m, k, V::is_boolean)?;
    }
    for k in ["platform", "platform-dev"] {
        field(&mut out, m, k, |v| {
            dependency_map(v) || v.as_array().is_some_and(|a| a.is_empty())
        })?;
    }
    field(&mut out, m, "stability-flags", |v| {
        v.as_object().is_some_and(|o| {
            o.len() <= 5000
                && o.iter()
                    .all(|(k, v)| token(k) && v.as_u64().is_some_and(|n| n <= 20))
        }) || v.as_array().is_some_and(|a| a.is_empty())
    })?;
    field(&mut out, m, "plugin-api-version", |v| {
        v.as_str().is_some_and(token)
    })?;
    if m.get("platform-overrides").is_some_and(|v| {
        !v.as_object().is_some_and(|o| o.is_empty()) && !v.as_array().is_some_and(|a| a.is_empty())
    }) {
        return Err("composer_platform_override");
    }
    Ok(V::Object(out))
}
impl ComposerSnapshot {
    pub fn prepare(a: &Analysis) -> Result<Self, &'static str> {
        if a.truncated {
            return Err("scan_truncated");
        }
        if a.issues
            .iter()
            .any(|i| i.module == "." && i.code == "external_config")
        {
            return Err("external_config_review");
        }
        let root = PathBuf::from(&a.root);
        let read = |n: &str| -> Result<(V, String), &'static str> {
            let expected = a
                .files
                .iter()
                .find(|f| f.path == n && f.status == "parsed")
                .and_then(|f| f.sha256.as_ref())
                .ok_or("missing_lock_or_manifest")?;
            let data = bounded_read(&root, &root.join(n), 8 * 1024 * 1024)?;
            let hash = format!("{:x}", Sha256::digest(&data));
            if &hash != expected {
                return Err("snapshot_changed");
            }
            let v = crate::manifests::json(
                std::str::from_utf8(&data)
                    .map_err(|_| "snapshot_encoding")?
                    .trim_start_matches('\u{feff}'),
            )
            .map_err(|_| "snapshot_invalid")?;
            Ok((v, hash))
        };
        let (m, mh) = read("composer.json")?;
        let (l, lh) = read("composer.lock")?;
        let manifest = clean_manifest(&m)?;
        let lock = clean_lock(&l)?;
        if manifest.get("version").is_none() {
            let root_name = manifest["name"].as_str();
            let references_root = lock["packages"]
                .as_array()
                .into_iter()
                .flatten()
                .chain(lock["packages-dev"].as_array().into_iter().flatten())
                .any(|row| {
                    ["require", "conflict", "replace", "provide"]
                        .iter()
                        .any(|k| root_name.is_some_and(|n| row[*k].get(n).is_some()))
                });
            let self_version = ["require", "require-dev", "conflict", "replace", "provide"]
                .iter()
                .any(|k| {
                    manifest[*k]
                        .as_object()
                        .is_some_and(|o| o.values().any(|v| v == "self.version"))
                });
            if references_root || self_version {
                return Err("root_version_review");
            }
        }
        Ok(Self {
            manifest,
            lock,
            manifest_sha256: mh,
            lock_sha256: lh,
        })
    }
    pub fn manifest_sha256(&self) -> &str {
        &self.manifest_sha256
    }
    pub fn lock_sha256(&self) -> &str {
        &self.lock_sha256
    }
    pub fn run(self, php: PreparedProbe, phar: ComposerPhar, scratch: &Path) -> ResolutionEvidence {
        let start = Instant::now();
        let mut ver = None;
        let result = self.execute(&php, &phar, scratch, &mut ver);
        let(status,explanation)=match result{
   Ok(())=>("native_composer_validation_passed","Native Composer validate and check-platform-reqs --lock passed on the bounded snapshot with the selected configured PHP. No installation, full resolution, payload integrity or autoload verification."),
   Err("lock_review")=>("native_review","Composer rejected the sanitized manifest/lock or freshness check. Review the original manifest; no install readiness claim."),
   Err("platform_review")=>("native_review","Composer's lock platform check returned nonzero. PHP, extension, Composer platform or runtime configuration requires review."),
   Err(e)=>(e,"Native Composer validation could not complete; no readiness claim.")
  };
        ResolutionEvidence {
            status: status.into(),
            manager: "composer".into(),
            runtime_sha256: php.sha256().into(),
            manager_sha256: Some(phar.sha256().into()),
            manager_version: ver,
            workspace_sha256: None,
            workspace_count: 0,
            manifest_sha256: self.manifest_sha256,
            lock_sha256: self.lock_sha256,
            metadata_sha256: None,
            metadata_count: 0,
            elapsed_ms: start.elapsed().as_millis() as u64,
            explanation: explanation.into(),
            native_edges: Vec::new(),
        }
    }
    fn execute(
        &self,
        php: &PreparedProbe,
        phar: &ComposerPhar,
        scratch: &Path,
        version: &mut Option<String>,
    ) -> Result<(), &'static str> {
        if php.mode() != "configured"
            || !php
                .path()
                .file_name()
                .and_then(|x| x.to_str())
                .is_some_and(|x| x.eq_ignore_ascii_case("php.exe"))
        {
            return Err("invalid_runtime");
        }
        if !safe_dir(scratch) || !scratch.is_dir() {
            return Err("unsafe_scratch");
        }
        crate::probe::ensure_scratch(scratch)?;
        let work = scratch.join(format!(
            "composer-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|_| "clock")?
                .as_nanos()
        ));
        fs::create_dir(&work).map_err(|_| "scratch_failed")?;
        let result = (|| {
            for (n, v) in [
                ("composer.json", &self.manifest),
                ("composer.lock", &self.lock),
            ] {
                fs::write(
                    work.join(n),
                    serde_json::to_vec(v).map_err(|_| "snapshot_invalid")?,
                )
                .map_err(|_| "scratch_failed")?;
            }
            fs::write(work.join("composer.phar"), &phar.bytes).map_err(|_| "scratch_failed")?;
            let cmd = |args: &[&str]| {
                let mut cmd = isolated_command(php.path(), &work)?;
                cmd.args([
                    "-d",
                    "auto_prepend_file=",
                    "-d",
                    "auto_append_file=",
                    "-d",
                    "opcache.preload=",
                ])
                .arg(work.join("composer.phar"))
                .args([
                    "--no-plugins",
                    "--no-scripts",
                    "--no-interaction",
                    "--no-ansi",
                ])
                .args(args)
                .env("COMPOSER_HOME", work.join("composer-home"))
                .env("COMPOSER_CACHE_DIR", work.join("cache"))
                .env("COMPOSER_DISABLE_NETWORK", "1")
                .env("COMPOSER_NO_AUDIT", "1")
                .env(
                    "COMPOSER_ROOT_VERSION",
                    self.manifest["version"].as_str().unwrap_or("1.0.0"),
                );
                run_bounded(cmd, &work, Duration::from_secs(20))
            };
            let (out, _) = cmd(&["--version"])?;
            let v = out
                .split_whitespace()
                .nth(2)
                .filter(|v| v.len() <= 100 && semver::Version::parse(v).is_ok())
                .ok_or("unrecognized_manager_version")?;
            *version = Some(v.to_owned());
            for name in ["stdout.txt", "stderr.txt"] {
                fs::remove_file(work.join(name)).map_err(|_| "scratch_failed")?;
            }
            cmd(&[
                "validate",
                "--no-check-publish",
                "--no-check-all",
                "--check-lock",
            ])
            .map_err(|e| {
                if e == "nonzero_exit" {
                    "lock_review"
                } else {
                    e
                }
            })?;
            for name in ["stdout.txt", "stderr.txt"] {
                fs::remove_file(work.join(name)).map_err(|_| "scratch_failed")?;
            }
            cmd(&["check-platform-reqs", "--lock", "--format=json"]).map_err(|e| {
                if e == "nonzero_exit" {
                    "platform_review"
                } else {
                    e
                }
            })?;
            Ok(())
        })();
        for name in [
            "composer.json",
            "composer.lock",
            "composer.phar",
            "stdout.txt",
            "stderr.txt",
        ] {
            let _ = fs::remove_file(work.join(name));
        }
        let _ = fs::remove_dir(&work);
        result
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn composer_snapshot_preserves_order_and_excludes_scripts() {
        let v=crate::manifests::json(r#"{"name":"example/app","require":{"php":"^8.3","ext-json":"*"},"scripts":{"post-install-cmd":"SECRET"},"extra":{"laravel":{"dont-discover":[]}},"config":{"allow-plugins":{"evil/plugin":true}}}"#).unwrap();
        let clean = clean_manifest(&v).unwrap();
        let s = serde_json::to_string(&clean).unwrap();
        assert!(s.contains(r#""require":{"php":"^8.3","ext-json":"*"}"#));
        assert!(!s.contains("SECRET"));
        assert!(!s.contains("evil/plugin"));
        assert!(
            clean_manifest(&json!({"repositories":[{"type":"path","url":"../private"}]})).is_err()
        );
        assert!(clean_manifest(&json!({"config":{"platform":{"php":"999"}}})).is_err());
    }
    #[test]
    fn lock_metadata_is_bounded_and_does_not_copy_payload_sources() {
        let mut v = json!({"content-hash":"12345678901234567890123456789012","packages":[{"name":"vendor/pkg","version":"1.0.0","require":{"php":"^8.3"},"dist":{"url":"https://private.example/token"},"autoload":{"files":["evil.php"]}}],"packages-dev":[],"aliases":[]});
        let c = clean_lock(&v).unwrap();
        assert_eq!(c["packages"][0]["require"]["php"], "^8.3");
        assert!(!c.to_string().contains("private"));
        assert!(!c.to_string().contains("evil.php"));
        v["packages"][0]["version"] = V::from("dev-main");
        assert!(clean_lock(&v).is_err());
    }
}
