//! Explicitly approved diagnostics. Not an untrusted-code sandbox.
use crate::{
    fs::{local_absolute, reparse},
    model::*,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProbeEvidence {
    pub tool: String,
    pub path: String,
    pub sha256: String,
    pub status: String,
    pub version: Option<String>,
    pub extensions: Vec<String>,
    pub extension_versions: std::collections::BTreeMap<String, String>,
    pub mode: String,
    pub elapsed_ms: u64,
}
pub struct PreparedProbe {
    path: PathBuf,
    tool: String,
    mode: String,
    sha256: String,
    _locked: File,
}
fn allowed(tool: &str, file: &str, mode: &str) -> bool {
    let expected = match tool {
        "node" => "node.exe",
        "bun" => "bun.exe",
        "php" => "php.exe",
        "python" => "python.exe",
        "rustc" => "rustc.exe",
        "go" => "go.exe",
        "dotnet" => "dotnet.exe",
        "java" => "java.exe",
        _ => return false,
    };
    file.eq_ignore_ascii_case(expected)
        && (mode == "clean" || tool == "php" && mode == "configured")
}
pub(crate) fn safe_dir(p: &Path) -> bool {
    local_absolute(p)
        && p.ancestors().all(|p| {
            p.as_os_str().is_empty() || fs::symlink_metadata(p).is_ok_and(|m| !reparse(&m))
        })
}
impl PreparedProbe {
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn sha256(&self) -> &str {
        &self.sha256
    }
    pub fn mode(&self) -> &str {
        &self.mode
    }
    pub fn prepare(c: &Candidate, mode: &str) -> Result<Self, &'static str> {
        if !cfg!(windows) || c.wrapper {
            return Err("unsupported_candidate");
        }
        let p = PathBuf::from(&c.path);
        if !safe_dir(&p)
            || !p
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| allowed(&c.tool, n, mode))
        {
            return Err("unsupported_candidate");
        }
        let path = fs::canonicalize(&p).map_err(|_| "unavailable")?;
        if !safe_dir(&path) || !path.is_file() {
            return Err("unsafe_path");
        }
        if c.tool == "rustc"
            && !path
                .to_string_lossy()
                .to_ascii_lowercase()
                .contains("\\toolchains\\")
        {
            return Err("rustup_proxy_not_allowed");
        }
        let mut opts = OpenOptions::new();
        opts.read(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            opts.share_mode(1).custom_flags(0x00200000);
        }
        let mut f = opts.open(&path).map_err(|_| "unavailable")?;
        let m = f.metadata().map_err(|_| "unavailable")?;
        if !m.is_file() || reparse(&m) || m.len() > 256 * 1024 * 1024 {
            return Err("unsafe_file");
        }
        #[cfg(windows)]
        {
            let resolved = crate::fs::final_path(&f).ok_or("unverified_handle")?;
            if !resolved
                .to_string_lossy()
                .eq_ignore_ascii_case(&path.to_string_lossy())
            {
                return Err("unsafe_handle");
            }
        }
        let mut head = [0u8; 2];
        f.read_exact(&mut head).map_err(|_| "unreadable")?;
        if &head != b"MZ" {
            return Err("not_pe");
        }
        f.seek(SeekFrom::Start(0)).map_err(|_| "unreadable")?;
        let mut h = Sha256::new();
        let mut buffer = [0u8; 65536];
        let mut total = 0u64;
        loop {
            let n = f.read(&mut buffer).map_err(|_| "unreadable")?;
            if n == 0 {
                break;
            }
            total += n as u64;
            if total > 256 * 1024 * 1024 {
                return Err("too_large");
            }
            h.update(&buffer[..n]);
        }
        Ok(Self {
            path,
            tool: c.tool.clone(),
            mode: mode.into(),
            sha256: format!("{:x}", h.finalize()),
            _locked: f,
        })
    }
    pub fn run(self, scratch: &Path) -> ProbeEvidence {
        let now = Instant::now();
        let mut e = ProbeEvidence {
            tool: self.tool.clone(),
            path: self.path.to_string_lossy().into_owned(),
            sha256: self.sha256.clone(),
            status: "failed".into(),
            version: None,
            extensions: vec![],
            extension_versions: Default::default(),
            mode: self.mode.clone(),
            elapsed_ms: 0,
        };
        let result = self.execute(scratch);
        match result {
            Ok((v, ext, versions)) => {
                e.status = "verified".into();
                e.version = Some(v);
                e.extensions = ext;
                e.extension_versions = versions
            }
            Err(s) => e.status = s.into(),
        }
        e.elapsed_ms = now.elapsed().as_millis() as u64;
        e
    }
    fn execute(&self, scratch: &Path) -> Result<ProbeOutput, &'static str> {
        if !safe_dir(scratch) || !scratch.is_dir() {
            return Err("unsafe_scratch");
        }
        ensure_scratch(scratch)?;
        let work = scratch.join(format!(
            "probe-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|_| "clock")?
                .as_nanos()
        ));
        fs::create_dir(&work).map_err(|_| "scratch_failed")?;
        // Only this newly-created directory is owned by the probe.
        let result = self.execute_in(&work);
        // Never recursively remove a directory populated by an executable.
        for name in ["stdout.txt", "stderr.txt"] {
            let _ = fs::remove_file(work.join(name));
        }
        let _ = fs::remove_dir(&work);
        result
    }
    fn execute_in(&self, work: &Path) -> Result<ProbeOutput, &'static str> {
        let mut cmd = isolated_command(&self.path, work)?;
        match self.tool.as_str() {
            "node" | "bun" => {
                cmd.arg("--version");
            }
            "python" => {
                cmd.args(["-I", "-S", "--version"]);
            }
            "php" => {
                if self.mode == "clean" {
                    cmd.arg("-n");
                }
                cmd.args(["-d","auto_prepend_file=","-d","auto_append_file=","-d","opcache.preload=","-r","$ext=[]; foreach(get_loaded_extensions() as $n){$ext[$n]=phpversion($n);} echo json_encode(['version'=>PHP_VERSION,'extensions'=>$ext]);"]);
            }
            "rustc" | "dotnet" => {
                cmd.arg("--version");
            }
            "go" => {
                cmd.arg("version");
            }
            "java" => {
                cmd.arg("-version");
            }
            _ => return Err("unsupported_candidate"),
        }
        let (o, err) = run_bounded(cmd, work, Duration::from_secs(8))?;
        // A warning during PHP extension loading is not a clean ABI/readiness check.
        if self.tool == "php" && !err.trim().is_empty() {
            return Err("php_startup_warning");
        }
        parse(&self.tool, &o, &err).ok_or("unrecognized_output")
    }
}
pub(crate) fn isolated_command(exe: &Path, work: &Path) -> Result<Command, &'static str> {
    let system = std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .filter(|p| safe_dir(p))
        .ok_or("system_root_unavailable")?;
    let mut cmd = Command::new(exe);
    cmd.current_dir(work)
        .env_clear()
        .env("SystemRoot", &system)
        .env("WINDIR", &system)
        .env("PATH", system.join("System32"))
        .env("TEMP", work)
        .env("TMP", work)
        .env("HOME", work)
        .env("USERPROFILE", work)
        .env("APPDATA", work)
        .env("LOCALAPPDATA", work)
        .env("DOTNET_CLI_HOME", work)
        .env("DOTNET_CLI_TELEMETRY_OPTOUT", "1")
        .env("DOTNET_SKIP_FIRST_TIME_EXPERIENCE", "1")
        .env("GOTOOLCHAIN", "local")
        .env("GOENV", "off")
        .env("GOPROXY", "off")
        .env("GOSUMDB", "off")
        .env("NODE_DISABLE_COMPILE_CACHE", "1")
        .stdin(Stdio::null());
    Ok(cmd)
}

pub(crate) fn scratch_within(root: &Path, max_bytes: u64, max_entries: usize) -> bool {
    if !safe_dir(root) || !root.is_dir() {
        return false;
    }
    let mut todo = vec![(root.to_path_buf(), 0usize)];
    let mut bytes = 0u64;
    let mut entries = 0usize;
    while let Some((dir, depth)) = todo.pop() {
        if depth > 12 {
            return false;
        }
        match fs::symlink_metadata(&dir) {
            Ok(m) if m.is_dir() && !reparse(&m) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            _ => return false,
        }
        let list = match fs::read_dir(dir) {
            Ok(v) => v,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => return false,
        };
        for e in list {
            let Ok(e) = e else { return false };
            entries += 1;
            if entries > max_entries {
                return false;
            }
            let m = match fs::symlink_metadata(e.path()) {
                Ok(v) => v,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(_) => return false,
            };
            if reparse(&m) {
                return false;
            }
            if m.is_dir() {
                todo.push((e.path(), depth + 1))
            } else if m.is_file() {
                bytes = bytes.saturating_add(m.len());
                if bytes > max_bytes {
                    return false;
                }
            } else {
                return false;
            }
        }
    }
    true
}
pub(crate) fn ensure_scratch(scratch: &Path) -> Result<(), &'static str> {
    if !scratch_within(scratch, 256 * 1024 * 1024, 5000) {
        return Err("scratch_retention_limit");
    }
    Ok(())
}

pub(crate) fn run_bounded(
    cmd: Command,
    work: &Path,
    timeout: Duration,
) -> Result<(String, String), &'static str> {
    let stdout = work.join("stdout.txt");
    let stderr = work.join("stderr.txt");
    let output = |p: &Path| {
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(p)
            .map_err(|_| "scratch_failed")
    };
    #[cfg(windows)]
    {
        let o = output(&stdout)?;
        let e = output(&stderr)?;
        crate::contained_process::run(&cmd, work, &o, &e, timeout)?;
    }
    #[cfg(not(windows))]
    {
        let _ = (cmd, work, timeout, output);
        return Err("unsupported_platform");
    }
    #[cfg(windows)]
    {
        let read = |p: &Path| -> Result<String, &'static str> {
            let root = fs::canonicalize(work).map_err(|_| "output_failed")?;
            let bytes = crate::fs::bounded_read(&root, p, 65536)?;
            String::from_utf8(bytes).map_err(|_| "output_encoding")
        };
        Ok((read(&stdout)?, read(&stderr)?))
    }
}

fn version(s: &str) -> Option<String> {
    let s = s.trim().trim_start_matches('v');
    if s.len() > 80
        || !s.as_bytes().first().is_some_and(u8::is_ascii_digit)
        || !s.contains('.')
        || !s
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".+-_".contains(&b))
    {
        return None;
    }
    Some(s.into())
}
type ProbeOutput = (
    String,
    Vec<String>,
    std::collections::BTreeMap<String, String>,
);
fn parse(tool: &str, stdout: &str, stderr: &str) -> Option<ProbeOutput> {
    if tool == "php" {
        let v: serde_json::Value = serde_json::from_str(stdout.trim()).ok()?;
        let ver = version(v["version"].as_str()?)?;
        let mut names = Vec::new();
        let mut versions = std::collections::BTreeMap::new();
        for (name, val) in v["extensions"].as_object()?.iter().take(256) {
            let name = name.to_ascii_lowercase().replace(' ', "-");
            if !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
            {
                continue;
            }
            let Some(name) = safe_name(&name) else {
                continue;
            };
            if let Some(v) = val.as_str().and_then(version) {
                versions.insert(name.clone(), v);
            }
            names.push(name);
        }
        return Some((ver, names, versions));
    }
    let s = match tool {
        "node" | "dotnet" | "bun" => stdout.trim(),
        "python" | "rustc" => stdout.split_whitespace().nth(1)?,
        "go" => stdout.split_whitespace().nth(2)?.strip_prefix("go")?,
        "java" => stderr.lines().next()?.split('"').nth(1)?,
        _ => return None,
    };
    Some((version(s)?, vec![], std::collections::BTreeMap::new()))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_recipe_only() {
        assert!(allowed("php", "php.exe", "configured"));
        assert!(!allowed("node", "node.cmd", "clean"));
        assert!(!allowed("node", "node.exe", "configured"));
        assert!(!allowed("composer", "composer.exe", "clean"));
    }
    #[test]
    fn safe_outputs() {
        assert_eq!(parse("node", "v22.1.0\n", "").unwrap().0, "22.1.0");
        assert!(parse("node", "https://private", "").is_none());
        assert_eq!(
            parse(
                "php",
                r#"{"version":"8.3.2","extensions":{"Core":"8.3.2","mbstring":"8.3.2","https://secret":false}}"#,
                ""
            )
            .unwrap()
            .1,
            vec!["core", "mbstring"]
        );
        assert_eq!(
            parse("go", "go version go1.23.0 windows/amd64", "")
                .unwrap()
                .0,
            "1.23.0"
        );
    }
}
