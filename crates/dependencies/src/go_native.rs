//! Native Go module graph using checksum-matched cached go.mod metadata only.
//! No Go package compilation, project execution, module source downloads or original writes.
use crate::{
    fs::bounded_read,
    model::*,
    probe::{ensure_scratch, isolated_command, run_bounded, safe_dir, PreparedProbe},
    ResolutionEvidence,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
const MAX_MODS: usize = 400;
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct NativeModuleEdge {
    pub from: String,
    pub to: String,
}
struct Module {
    path: String,
    version: String,
    checksum: String,
}
pub struct GoSnapshot {
    manifest: Vec<u8>,
    sum: Vec<u8>,
    mhash: String,
    lhash: String,
    root_name: String,
    modules: Vec<Module>,
    required: BTreeSet<(String, String)>,
}
pub struct GoCache {
    root: PathBuf,
    items: Vec<(PathBuf, Vec<u8>)>,
    hash: String,
}
fn segment(s: &str) -> bool {
    if s.is_empty()
        || s.len() > 100
        || s.starts_with('.')
        || s.ends_with('.')
        || s.contains("..")
        || !s
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    {
        return false;
    }
    let stem = s.split('.').next().unwrap_or("").to_ascii_uppercase();
    !matches!(
        stem.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}
fn module(s: &str) -> bool {
    s.len() <= 180 && s.split('/').all(segment)
}
fn version(s: &str) -> bool {
    s.len() <= 120
        && s.strip_prefix('v')
            .is_some_and(|x| semver::Version::parse(x).is_ok())
}
fn go_version(s: &str) -> bool {
    let mut p = s.split('.');
    p.next()
        .is_some_and(|x| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit()))
        && p.next()
            .is_some_and(|x| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit()))
        && p.next()
            .is_none_or(|x| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit()))
        && p.next().is_none()
}
fn escaped(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_uppercase() {
            out.push('!');
            out.push(c.to_ascii_lowercase())
        } else {
            out.push(c)
        }
    }
    out
}
type Requirements = BTreeSet<(String, String)>;
fn parse_manifest(s: &str) -> Result<(String, Requirements), &'static str> {
    let mut root = None;
    let mut go = false;
    let mut toolchain = false;
    let mut block = None;
    let mut required = BTreeSet::new();
    for line in s.lines() {
        let line = line.split("//").next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let words: Vec<_> = line.split_whitespace().collect();
        if words == [")"] {
            if block.take().is_none() {
                return Err("unsupported_go_manifest");
            }
            continue;
        }
        if let Some(kind) = block {
            if words.len() != 2 || !module(words[0]) || !version(words[1]) {
                return Err("unsupported_go_manifest");
            }
            if kind == "require" && !required.insert((words[0].into(), words[1].into())) {
                return Err("duplicate_go_requirement");
            }
            continue;
        }
        match words.as_slice() {
            ["module", n] if module(n) && root.is_none() => root = Some((*n).to_owned()),
            ["go", v] if go_version(v) && !go => go = true,
            ["toolchain", v] if !toolchain && v.strip_prefix("go").is_some_and(go_version) => {
                toolchain = true
            }
            [kind, "("] if matches!(*kind, "require" | "exclude") => block = Some(*kind),
            [kind, n, v] if matches!(*kind, "require" | "exclude") && module(n) && version(v) => {
                if *kind == "require" && !required.insert(((*n).into(), (*v).into())) {
                    return Err("duplicate_go_requirement");
                }
            }
            _ => return Err("unsupported_go_manifest"),
        }
        if required.len() > MAX_MODS {
            return Err("go_metadata_limit");
        }
    }
    if block.is_some() || !go {
        return Err("unsupported_go_manifest");
    }
    Ok((root.ok_or("unsupported_go_manifest")?, required))
}
fn parse_sum(s: &str) -> Result<Vec<Module>, &'static str> {
    let mut map = BTreeMap::new();
    let mut all = BTreeSet::new();
    for l in s.lines() {
        if l.trim().is_empty() {
            continue;
        }
        let w: Vec<_> = l.split_whitespace().collect();
        if w.len() != 3
            || !module(w[0])
            || !version(w[1].strip_suffix("/go.mod").unwrap_or(w[1]))
            || !w[2]
                .strip_prefix("h1:")
                .is_some_and(|s| STANDARD.decode(s).is_ok_and(|b| b.len() == 32))
        {
            return Err("unsupported_go_sum");
        }
        if all.len() >= MAX_MODS * 2 || !all.insert((w[0], w[1])) {
            return Err("go_metadata_limit");
        }
        if let Some(v) = w[1].strip_suffix("/go.mod") {
            map.insert((w[0], v), w[2]);
        }
    }
    if map.len() > MAX_MODS {
        return Err("go_metadata_limit");
    }
    Ok(map
        .into_iter()
        .map(|((n, v), h)| Module {
            path: n.into(),
            version: v.into(),
            checksum: h.into(),
        })
        .collect())
}
fn module_hash(b: &[u8]) -> String {
    let line = format!("{:x}  go.mod\n", Sha256::digest(b));
    format!("h1:{}", STANDARD.encode(Sha256::digest(line.as_bytes())))
}
impl GoSnapshot {
    pub fn prepare(a: &Analysis) -> Result<Self, &'static str> {
        if a.truncated {
            return Err("scan_truncated");
        }
        let root = PathBuf::from(&a.root);
        for n in ["go.work", "go.work.sum"] {
            if fs::symlink_metadata(root.join(n)).is_ok() {
                return Err("unsupported_go_workspace");
            }
        }
        if a.files
            .iter()
            .any(|f| f.path != "go.mod" && f.path.ends_with("/go.mod"))
        {
            return Err("unsupported_go_workspace");
        }
        let read = |n: &str, optional: bool| -> Result<(Vec<u8>, String), &'static str> {
            let f = a.files.iter().find(|f| f.path == n);
            if optional
                && f.is_none()
                && fs::symlink_metadata(root.join(n))
                    .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
            {
                return Ok((vec![], String::new()));
            }
            let expected = f.and_then(|f| f.sha256.as_ref()).ok_or("missing_go_file")?;
            let b = bounded_read(&root, &root.join(n), 1024 * 1024)?;
            let h = format!("{:x}", Sha256::digest(&b));
            if &h != expected {
                return Err("snapshot_changed");
            }
            Ok((b, h))
        };
        let (manifest, mhash) = read("go.mod", false)?;
        let (sum, lhash) = read("go.sum", true)?;
        let (root_name, required) =
            parse_manifest(std::str::from_utf8(&manifest).map_err(|_| "snapshot_encoding")?)?;
        let modules = parse_sum(std::str::from_utf8(&sum).map_err(|_| "snapshot_encoding")?)?;
        if required
            .iter()
            .any(|(n, v)| !modules.iter().any(|m| m.path == *n && m.version == *v))
        {
            return Err("missing_go_mod_checksum");
        }
        Ok(Self {
            manifest,
            sum,
            mhash,
            lhash,
            root_name,
            modules,
            required,
        })
    }
    pub fn manifest_sha256(&self) -> &str {
        &self.mhash
    }
    pub fn lock_sha256(&self) -> &str {
        &self.lhash
    }
    pub fn needs_cache(&self) -> bool {
        !self.modules.is_empty()
    }
    pub fn cache(&self, path: Option<&Path>) -> Result<GoCache, &'static str> {
        let mut hash = Sha256::new();
        let mut items = vec![];
        let mut total = 0usize;
        let root = match path {
            Some(p) if safe_dir(p) && p.is_dir() => {
                fs::canonicalize(p).map_err(|_| "go_cache_unavailable")?
            }
            None if !self.needs_cache() => PathBuf::new(),
            _ => return Err("go_cache_unavailable"),
        };
        for m in &self.modules {
            let relative = PathBuf::from("cache/download")
                .join(escaped(&m.path))
                .join("@v")
                .join(format!("{}.mod", escaped(&m.version)));
            let b = bounded_read(&root, &root.join(&relative), 256 * 1024)
                .map_err(|_| "missing_go_cache_metadata")?;
            if module_hash(&b) != m.checksum {
                return Err("go_mod_checksum_mismatch");
            }
            total += b.len();
            if total > 8 * 1024 * 1024 {
                return Err("go_metadata_limit");
            }
            hash.update((m.path.len() as u64).to_le_bytes());
            hash.update(m.path.as_bytes());
            hash.update(m.version.as_bytes());
            hash.update(Sha256::digest(&b));
            items.push((relative, b));
        }
        Ok(GoCache {
            root,
            items,
            hash: format!("{:x}", hash.finalize()),
        })
    }
    pub fn run(self, go: PreparedProbe, cache: GoCache, scratch: &Path) -> ResolutionEvidence {
        let start = Instant::now();
        let mut manager_version = None;
        let mut edges = vec![];
        let result = self.execute(&go, &cache, scratch, &mut manager_version, &mut edges);
        let(status,explanation)=match result{
   Ok(())=>("native_go_graph_passed","Native Go module graph produced from a bounded single-root manifest and go.sum-matched offline cached module metadata. Graph is module selection evidence, not package payload, build or active runtime verification."),
   Err("nonzero_exit")|Err("sum_changed")=>("native_review","Go could not confirm the module graph using only captured offline metadata. Missing metadata, invalid graph or stale checksums require review."),
   Err(e)=>(e,"Native Go validation did not complete; no readiness claim.")
  };
        ResolutionEvidence {
            status: status.into(),
            manager: "go".into(),
            runtime_sha256: go.sha256().into(),
            manager_sha256: None,
            manager_version,
            workspace_sha256: None,
            workspace_count: 0,
            manifest_sha256: self.mhash,
            lock_sha256: self.lhash,
            metadata_sha256: Some(cache.hash),
            metadata_count: cache.items.len(),
            elapsed_ms: start.elapsed().as_millis() as u64,
            explanation: explanation.into(),
            native_edges: edges,
        }
    }
    fn execute(
        &self,
        go: &PreparedProbe,
        cache: &GoCache,
        scratch: &Path,
        manager_version: &mut Option<String>,
        edges: &mut Vec<NativeModuleEdge>,
    ) -> Result<(), &'static str> {
        if go.mode() != "clean"
            || !go
                .path()
                .file_name()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.eq_ignore_ascii_case("go.exe"))
        {
            return Err("invalid_runtime");
        }
        ensure_scratch(scratch)?;
        let work = scratch.join(format!(
            "go-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|_| "clock")?
                .as_nanos()
        ));
        fs::create_dir(&work).map_err(|_| "scratch_failed")?;
        let result = (|| {
            fs::create_dir_all(work.join("go/telemetry")).map_err(|_| "scratch_failed")?;
            fs::write(work.join("go/telemetry/mode"), "off").map_err(|_| "scratch_failed")?;
            let temp = work.join("temp");
            fs::create_dir(&temp).map_err(|_| "scratch_failed")?;
            let mc = work.join("modcache");
            fs::create_dir(&mc).map_err(|_| "scratch_failed")?;
            for (p, b) in &cache.items {
                let target = mc.join(p);
                fs::create_dir_all(target.parent().ok_or("scratch_failed")?)
                    .map_err(|_| "scratch_failed")?;
                fs::write(target, b).map_err(|_| "scratch_failed")?;
            }
            fs::write(work.join("go.mod"), &self.manifest).map_err(|_| "scratch_failed")?;
            if !self.sum.is_empty() {
                fs::write(work.join("go.sum"), &self.sum).map_err(|_| "scratch_failed")?
            }
            let cmd = |args: &[&str]| {
                let mut c = isolated_command(go.path(), &work)?;
                c.args(args)
                    .env("TEMP", &temp)
                    .env("TMP", &temp)
                    .env("GOWORK", "off")
                    .env("GOFLAGS", "")
                    .env("GO111MODULE", "on")
                    .env("GOMODCACHE", &mc)
                    .env("GOCACHE", work.join("buildcache"))
                    .env("GOPATH", work.join("gopath"))
                    .env("GOTELEMETRY", "off")
                    .env(
                        "GOROOT",
                        go.path()
                            .parent()
                            .and_then(Path::parent)
                            .ok_or("invalid_runtime")?,
                    );
                run_bounded(c, &work, Duration::from_secs(20))
            };
            let (out, err) = cmd(&["version"])?;
            let v = out
                .split_whitespace()
                .nth(2)
                .and_then(|v| v.strip_prefix("go"))
                .filter(|v| go_version(v))
                .ok_or("unsupported_go_version")?;
            if !err.trim().is_empty() {
                return Err("go_warning_review");
            }
            *manager_version = Some(v.into());
            for n in ["stdout.txt", "stderr.txt"] {
                fs::remove_file(work.join(n)).map_err(|_| "scratch_failed")?
            }
            let (out, err) = cmd(&["mod", "graph"])?;
            if !err.trim().is_empty() {
                return Err("go_warning_review");
            }
            let check_node = |s: &str| -> bool {
                if s == self.root_name {
                    return true;
                }
                if let Some(v) = s.strip_prefix("go@") {
                    return go_version(v);
                }
                if let Some(v) = s.strip_prefix("toolchain@go") {
                    return go_version(v);
                }
                s.rsplit_once('@').is_some_and(|(n, v)| {
                    self.modules.iter().any(|m| m.path == n && m.version == v)
                })
            };
            let mut found = BTreeSet::new();
            let mut graph = vec![];
            for line in out.lines() {
                let w: Vec<_> = line.split_whitespace().collect();
                if graph.len() >= 2000 || w.len() != 2 || !check_node(w[0]) || !check_node(w[1]) {
                    return Err("unsupported_go_graph");
                }
                if w[0] == self.root_name {
                    if let Some((n, v)) = w[1].rsplit_once('@') {
                        found.insert((n.to_owned(), v.to_owned()));
                    }
                }
                graph.push(NativeModuleEdge {
                    from: w[0].into(),
                    to: w[1].into(),
                });
            }
            if !self.required.is_subset(&found) {
                return Err("go_graph_incomplete");
            }
            if fs::read(work.join("go.mod")).map_err(|_| "scratch_failed")? != self.manifest {
                return Err("sum_changed");
            }
            let after = match fs::read(work.join("go.sum")) {
                Ok(b) => b,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => vec![],
                Err(_) => return Err("scratch_failed"),
            };
            if after != self.sum {
                return Err("sum_changed");
            }
            *edges = graph;
            Ok(())
        })();
        for n in ["go.mod", "go.sum", "stdout.txt", "stderr.txt"] {
            let _ = fs::remove_file(work.join(n));
        }
        // Remove only pre-created exact metadata files; no recursive deletion of executable output.
        for (p, _) in &cache.items {
            let _ = fs::remove_file(work.join("modcache").join(p));
        }
        let _ = fs::remove_dir(&work);
        result
    }
}
impl GoCache {
    pub fn root(&self) -> &Path {
        &self.root
    }
    pub fn sha256(&self) -> &str {
        &self.hash
    }
    pub fn count(&self) -> usize {
        self.items.len()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn go_metadata_scope_and_hash() {
        assert!(
            parse_manifest("module example.test/a\ngo 1.23.0\nrequire rsc.io/quote v1.5.2\n")
                .is_ok()
        );
        assert!(parse_manifest("module a\ngo 1.23\nreplace a => ../b\n").is_err());
        assert!(!module("example.test/CON"));
        assert!(!module("example.test/../escape"));
        assert_eq!(escaped("GitHub.com/Org/Repo"), "!git!hub.com/!org/!repo");
        assert_eq!(
            module_hash(b""),
            format!(
                "h1:{}",
                STANDARD.encode(Sha256::digest(
                    format!("{:x}  go.mod\n", Sha256::digest(b"")).as_bytes()
                ))
            )
        );
    }
}
