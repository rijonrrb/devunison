//! Native pip check over copied, bounded distribution headers. Does not load project site code.
use crate::{
    fs::{bounded_read, reparse},
    model::*,
    probe::{ensure_scratch, isolated_command, run_bounded, safe_dir, PreparedProbe},
    ResolutionEvidence,
};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
pub struct PythonMetadataSnapshot {
    rows: BTreeMap<String, String>,
    digest: String,
}
pub struct PipEntry {
    path: PathBuf,
    digest: String,
}
fn package_name(s: &str) -> Option<String> {
    if s.is_empty()
        || s.len() > 120
        || !s.as_bytes().first()?.is_ascii_alphanumeric()
        || !s.as_bytes().last()?.is_ascii_alphanumeric()
        || !s
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    {
        return None;
    }
    let mut out = String::new();
    for c in s.chars() {
        if matches!(c, '.' | '_' | '-') {
            if !out.ends_with('_') {
                out.push('_')
            }
        } else {
            out.push(c.to_ascii_lowercase())
        }
    }
    Some(out)
}
fn requirement(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 768
        && !s.contains('@')
        && !s.contains("://")
        && !s.contains('\\')
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b" ._+-~^<>=!*,|()[];'\"".contains(&b))
}
fn clean_metadata(s: &str) -> Result<(String, String), &'static str> {
    if s.lines().take(4097).take_while(|l| !l.is_empty()).count() > 4096 {
        return Err("python_metadata_limit");
    }
    let mut fields: Vec<(String, String)> = vec![];
    let keys = [
        "Metadata-Version",
        "Name",
        "Version",
        "Requires-Dist",
        "Requires-Python",
        "Provides-Extra",
    ];
    let mut current: Option<usize> = None;
    for line in s.lines().take(4096) {
        if line.is_empty() {
            break;
        }
        if line.starts_with([' ', '\t']) {
            if let Some(i) = current {
                let row = &mut fields[i].1;
                row.push(' ');
                row.push_str(line.trim());
                if row.len() > 768 {
                    return Err("unsupported_python_metadata");
                }
            }
            continue;
        }
        current = None;
        let Some((key, value)) = line.split_once(':') else {
            return Err("invalid_python_metadata");
        };
        if let Some(key) = keys.iter().find(|k| k.eq_ignore_ascii_case(key)) {
            if value.trim().len() > 768 {
                return Err("unsupported_python_metadata");
            }
            fields.push(((*key).into(), value.trim().into()));
            current = Some(fields.len() - 1);
        }
    }
    let one = |k: &str| -> Result<&str, &'static str> {
        let mut values = fields
            .iter()
            .filter(|(key, _)| key == k)
            .map(|(_, v)| v.as_str());
        let first = values.next().ok_or("invalid_python_metadata")?;
        if values.next().is_some() {
            return Err("duplicate_python_metadata");
        }
        Ok(first)
    };
    let name = package_name(one("Name")?).ok_or("invalid_python_name")?;
    let version = one("Version")?
        .parse::<pep440_rs::Version>()
        .map_err(|_| "invalid_python_version")?
        .to_string();
    if version.len() > 100
        || !version
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".!+-_".contains(&b))
    {
        return Err("invalid_python_version");
    }
    let metadata_version = one("Metadata-Version")?;
    if !["1.0", "1.1", "1.2", "2.1", "2.2", "2.3", "2.4", "2.5"].contains(&metadata_version) {
        return Err("unsupported_python_metadata");
    }
    let mut result = format!(
        "Metadata-Version: {metadata_version}\nName: {}\nVersion: {version}\n",
        one("Name")?
    );
    let mut python_seen = false;
    for (k, v) in &fields {
        match k.as_str() {
            "Requires-Dist" => {
                if !requirement(v) {
                    return Err("unsupported_python_requirement");
                }
            }
            "Requires-Python" => {
                if python_seen || v.parse::<pep440_rs::VersionSpecifiers>().is_err() {
                    return Err("unsupported_python_requirement");
                }
                python_seen = true
            }
            "Provides-Extra" => {
                if package_name(v).is_none() {
                    return Err("unsupported_python_requirement");
                }
            }
            _ => continue,
        }
        result.push_str(&format!("{k}: {v}\n"));
    }
    result.push('\n');
    Ok((format!("{name}-{version}.dist-info"), result))
}
impl PythonMetadataSnapshot {
    pub fn prepare(a: &Analysis) -> Result<Self, &'static str> {
        if a.truncated {
            return Err("scan_truncated");
        }
        let root = PathBuf::from(&a.root);
        let site = root.join(".venv/Lib/site-packages");
        if !safe_dir(&site) || !site.is_dir() {
            return Err("project_venv_unavailable");
        }
        let mut rows = BTreeMap::new();
        let mut hashes = BTreeMap::new();
        let mut names = BTreeSet::new();
        let mut bytes = 0usize;
        for (i, e) in fs::read_dir(&site)
            .map_err(|_| "project_venv_unavailable")?
            .enumerate()
        {
            if i >= 6000 {
                return Err("python_metadata_limit");
            }
            let e = e.map_err(|_| "python_metadata_unavailable")?;
            let name = e
                .file_name()
                .into_string()
                .map_err(|_| "unsupported_python_metadata")?;
            let n = name.to_ascii_lowercase();
            if n.ends_with(".pth") || n.ends_with(".egg-link") || n.ends_with(".egg-info") {
                return Err("python_extended_environment_review");
            }
            if !n.ends_with(".dist-info") {
                continue;
            }
            let m = fs::symlink_metadata(e.path()).map_err(|_| "python_metadata_unavailable")?;
            if !m.is_dir() || reparse(&m) || rows.len() >= 800 {
                return Err("python_metadata_limit");
            }
            let raw = bounded_read(&root, &e.path().join("METADATA"), 256 * 1024)?;
            bytes = bytes.saturating_add(raw.len());
            if bytes > 16 * 1024 * 1024 {
                return Err("python_metadata_limit");
            }
            let (target, clean) =
                clean_metadata(std::str::from_utf8(&raw).map_err(|_| "invalid_python_metadata")?)?;
            let canonical_name = target
                .split_once('-')
                .ok_or("invalid_python_metadata")?
                .0
                .to_owned();
            if !names.insert(canonical_name) {
                return Err("ambiguous_python_distribution");
            }
            hashes.insert(name, format!("{:x}", Sha256::digest(raw)));
            rows.insert(target, clean);
        }
        if rows.is_empty() {
            return Err("project_metadata_empty");
        }
        let digest = format!(
            "{:x}",
            Sha256::digest(serde_json::to_vec(&hashes).map_err(|_| "snapshot_invalid")?)
        );
        Ok(Self { rows, digest })
    }
    pub fn sha256(&self) -> &str {
        &self.digest
    }
    pub fn count(&self) -> usize {
        self.rows.len()
    }
    pub fn run(self, python: PreparedProbe, pip: PipEntry, scratch: &Path) -> ResolutionEvidence {
        let start = Instant::now();
        let mut manager_version = None;
        let result = self.execute(&python, &pip, scratch, &mut manager_version);
        let (status,explanation)=match result{
   Ok(())=>("native_python_metadata_passed","Native pip check and Requires-Python constraints passed for the captured conventional .venv distribution headers using the selected base Python marker context. Does not verify project lock/direct declarations, installed code, ABI or the actual venv interpreter."),
   Err("nonzero_exit")=>("native_review","Native pip check or Requires-Python verification returned nonzero. Review missing or incompatible installed distribution metadata and selected Python context."),
   Err(e)=>(e,"Native Python metadata verification could not complete; no environment readiness claim.")
  };
        ResolutionEvidence {
            status: status.into(),
            manager: "pip".into(),
            runtime_sha256: python.sha256().into(),
            manager_sha256: Some(pip.sha256().into()),
            manager_version,
            workspace_sha256: None,
            workspace_count: 0,
            manifest_sha256: String::new(),
            lock_sha256: String::new(),
            metadata_sha256: Some(self.digest),
            metadata_count: self.rows.len(),
            elapsed_ms: start.elapsed().as_millis() as u64,
            explanation: explanation.into(),
            native_edges: Vec::new(),
        }
    }
    fn execute(
        &self,
        python: &PreparedProbe,
        pip: &PipEntry,
        scratch: &Path,
        manager_version: &mut Option<String>,
    ) -> Result<(), &'static str> {
        if python.mode() != "clean"
            || !python
                .path()
                .file_name()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.eq_ignore_ascii_case("python.exe"))
        {
            return Err("invalid_runtime");
        }
        let expected = PipEntry::prepare(python)?;
        if expected.path != pip.path || expected.digest != pip.digest {
            return Err("pip_entry_changed");
        }
        ensure_scratch(scratch)?;
        let work = scratch.join(format!(
            "pip-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|_| "clock")?
                .as_nanos()
        ));
        fs::create_dir(&work).map_err(|_| "scratch_failed")?;
        let result = (|| {
            let site = work.join("metadata");
            fs::create_dir(&site).map_err(|_| "scratch_failed")?;
            for (name, data) in &self.rows {
                let dir = site.join(name);
                fs::create_dir(&dir).map_err(|_| "scratch_failed")?;
                fs::write(dir.join("METADATA"), data).map_err(|_| "scratch_failed")?;
            }
            let mut cmd = isolated_command(python.path(), &work)?;
            cmd.args(["-I", "-S", "-B", "-c", SCRIPT])
                .arg(&pip.path)
                .arg(&site)
                .env("PIP_CONFIG_FILE", "NUL")
                .env("PIP_NO_INDEX", "1")
                .env("PIP_DISABLE_PIP_VERSION_CHECK", "1");
            let (out, err) = run_bounded(cmd, &work, Duration::from_secs(30))?;
            if !err.trim().is_empty() {
                return Err("pip_warning_review");
            }
            let version = out
                .lines()
                .find_map(|line| line.strip_prefix("DEVUNISON_PIP_VERSION="))
                .filter(|v| v.len() <= 100 && v.parse::<pep440_rs::Version>().is_ok())
                .ok_or("unrecognized_manager_version")?;
            if !out.lines().any(|l| l == "No broken requirements found.") {
                return Err("unrecognized_pip_output");
            }
            *manager_version = Some(version.into());
            Ok(())
        })();
        for name in self.rows.keys() {
            let dir = work.join("metadata").join(name);
            let _ = fs::remove_file(dir.join("METADATA"));
            let _ = fs::remove_dir(dir);
        }
        let _ = fs::remove_dir(work.join("metadata"));
        for n in ["stdout.txt", "stderr.txt"] {
            let _ = fs::remove_file(work.join(n));
        }
        let _ = fs::remove_dir(&work);
        result
    }
}
impl PipEntry {
    pub fn prepare(python: &PreparedProbe) -> Result<Self, &'static str> {
        let base = python.path().parent().ok_or("pip_unavailable")?;
        let path = base.join("Lib/site-packages/pip/__init__.py");
        if !safe_dir(&path) {
            return Err("pip_unavailable");
        }
        let bytes = bounded_read(base, &path, 256 * 1024)?;
        Ok(Self {
            path,
            digest: format!("{:x}", Sha256::digest(bytes)),
        })
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn sha256(&self) -> &str {
        &self.digest
    }
}
// Load only trusted pip code using its explicit package path. The snapshot directory contains
// METADATA files only, no .pth, modules, scripts, or project code. The installed pip CLI performs
// PEP 508 dependency and marker evaluation using the selected interpreter's context.
const SCRIPT: &str = r#"
import sys, importlib.util, importlib.metadata, pathlib, platform
entry=pathlib.Path(sys.argv[1])
site=sys.argv[2]
spec=importlib.util.spec_from_file_location("pip",entry,submodule_search_locations=[str(entry.parent)])
if spec is None or spec.loader is None:
    raise SystemExit(2)
pip=importlib.util.module_from_spec(spec)
sys.modules["pip"]=pip
spec.loader.exec_module(pip)
sys.path.append(site)
from pip._vendor.packaging.specifiers import SpecifierSet
from pip._vendor.packaging.version import Version
from pip._vendor.packaging.requirements import Requirement
for dist in importlib.metadata.distributions(path=[site]):
    for value in dist.metadata.get_all("Requires-Dist",[]):
        if Requirement(value).url is not None:
            raise SystemExit(1)
    constraint=dist.metadata.get("Requires-Python")
    if constraint and not SpecifierSet(constraint).contains(Version(platform.python_version()),prereleases=True):
        raise SystemExit(1)
print("DEVUNISON_PIP_VERSION="+pip.__version__,flush=True)
from pip._internal.cli.main import main
raise SystemExit(main(["--isolated","--disable-pip-version-check","check"]))
"#;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sanitized_python_metadata_excludes_project_text_and_rejects_urls() {
        let (name,body)=clean_metadata("Metadata-Version: 2.4\nName: Demo-Pkg\nVersion: 1.0\nRequires-Dist: other>=2; python_version >= '3.10'\nSummary: SECRET\n\nSECRET BODY").unwrap();
        assert_eq!(name, "demo_pkg-1.0.dist-info");
        assert!(body.contains("other>=2"));
        assert!(!body.contains("SECRET"));
        assert!(clean_metadata("Metadata-Version: 2.4\nName: demo\nVersion: 1\nRequires-Dist: private @ https://secret.example/x\n\n").is_err());
        assert!(
            clean_metadata("Metadata-Version: 2.4\nName: demo\nName: other\nVersion: 1\n\n")
                .is_err()
        );
    }
}
