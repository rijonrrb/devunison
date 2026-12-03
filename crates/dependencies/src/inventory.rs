use crate::{
    fs::{local_absolute, reparse},
    model::*,
};
use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    time::Instant,
};
const TOOLS: &[(&str, &[&str])] = &[
    ("node", &["node"]),
    ("npm", &["npm"]),
    ("pnpm", &["pnpm"]),
    ("yarn", &["yarn"]),
    ("bun", &["bun"]),
    ("deno", &["deno"]),
    ("corepack", &["corepack"]),
    ("python", &["python", "python3"]),
    ("py", &["py"]),
    ("pip", &["pip", "pip3"]),
    ("uv", &["uv"]),
    ("poetry", &["poetry"]),
    ("pipenv", &["pipenv"]),
    ("conda", &["conda"]),
    ("php", &["php"]),
    ("composer", &["composer"]),
    ("java", &["java"]),
    ("javac", &["javac"]),
    ("maven", &["mvn"]),
    ("gradle", &["gradle"]),
    ("dotnet", &["dotnet"]),
    ("rustc", &["rustc"]),
    ("cargo", &["cargo"]),
    ("rustup", &["rustup"]),
    ("go", &["go"]),
    ("flutter", &["flutter"]),
    ("dart", &["dart"]),
    ("adb", &["adb"]),
    ("sdkmanager", &["sdkmanager"]),
    ("ruby", &["ruby"]),
    ("gem", &["gem"]),
    ("bundler", &["bundle", "bundler"]),
    ("cmake", &["cmake"]),
    ("ninja", &["ninja"]),
    ("msvc", &["cl"]),
    ("gcc", &["gcc"]),
    ("g++", &["g++"]),
    ("clang", &["clang"]),
    ("git", &["git"]),
    ("docker", &["docker"]),
    ("podman", &["podman"]),
    ("vcpkg", &["vcpkg"]),
    ("conan", &["conan"]),
    ("make", &["make", "mingw32-make"]),
    ("kotlin", &["kotlinc"]),
    ("scala", &["scala"]),
    ("sbt", &["sbt"]),
    ("swift", &["swift"]),
    ("lua", &["lua"]),
    ("zig", &["zig"]),
    ("perl", &["perl"]),
    ("r", &["R", "Rscript"]),
    ("elixir", &["elixir"]),
    ("mix", &["mix"]),
    ("erlang", &["erl"]),
    ("godot", &["godot"]),
    ("unity", &["Unity"]),
    ("unreal", &["UnrealEditor"]),
    ("mysql", &["mysql", "mysqld"]),
    ("postgresql", &["psql", "postgres"]),
    ("redis", &["redis-server"]),
    ("nginx", &["nginx"]),
    ("apache", &["httpd"]),
    ("mongod", &["mongod"]),
    ("mise", &["mise"]),
    ("fnm", &["fnm"]),
    ("nvm", &["nvm"]),
    ("volta", &["volta"]),
    ("winget", &["winget"]),
    ("scoop", &["scoop"]),
    ("chocolatey", &["choco"]),
    ("brew", &["brew"]),
];
fn root_ok(p: &Path) -> bool {
    local_absolute(p)
        && p.ancestors().all(|x| {
            x.as_os_str().is_empty() || fs::symlink_metadata(x).is_ok_and(|m| !reparse(&m))
        })
}
fn add_dir(dirs: &mut Vec<PathBuf>, seen: &mut BTreeSet<String>, p: PathBuf) {
    if dirs.len() >= 256 || !root_ok(&p) || !p.is_dir() {
        return;
    }
    let Ok(c) = fs::canonicalize(p) else { return };
    let k = if cfg!(windows) {
        c.to_string_lossy().to_lowercase()
    } else {
        c.to_string_lossy().into_owned()
    };
    if seen.insert(k) {
        dirs.push(c)
    }
}
fn children(path: &Path, limit: usize) -> Vec<PathBuf> {
    if !root_ok(path) {
        return Vec::new();
    }
    let mut rows = fs::read_dir(path)
        .ok()
        .into_iter()
        .flatten()
        .take(limit + 1)
        .filter_map(Result::ok)
        .filter_map(|e| {
            let p = e.path();
            fs::symlink_metadata(&p)
                .ok()
                .filter(|m| m.is_dir() && !reparse(m))
                .map(|_| p)
        })
        .collect::<Vec<_>>();
    rows.sort();
    rows.truncate(limit);
    rows
}
fn pe_arch(path: &Path) -> Option<String> {
    let mut f = File::open(path).ok()?;
    let mut h = [0u8; 64];
    f.read_exact(&mut h).ok()?;
    if &h[..2] != b"MZ" {
        return None;
    }
    let off = u32::from_le_bytes(h[60..64].try_into().ok()?) as u64;
    if !(64..=1024 * 1024).contains(&off) {
        return None;
    }
    f.seek(SeekFrom::Start(off)).ok()?;
    let mut pe = [0; 6];
    f.read_exact(&mut pe).ok()?;
    if &pe[..4] != b"PE\0\0" {
        return None;
    }
    match u16::from_le_bytes([pe[4], pe[5]]) {
        0x8664 => Some("x64"),
        0xaa64 => Some("arm64"),
        0x14c => Some("x86"),
        0x1c4 => Some("arm"),
        _ => None,
    }
    .map(str::to_owned)
}
#[cfg(windows)]
fn version_resource(path: &Path) -> Option<String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW, VS_FIXEDFILEINFO,
    };
    let mut w: Vec<u16> = path.as_os_str().encode_wide().collect();
    w.push(0);
    let mut handle = 0;
    let n = unsafe { GetFileVersionInfoSizeW(w.as_ptr(), &mut handle) };
    if n == 0 || n > 1024 * 1024 {
        return None;
    }
    let mut data = vec![0u8; n as usize];
    if unsafe { GetFileVersionInfoW(w.as_ptr(), 0, n, data.as_mut_ptr().cast()) } == 0 {
        return None;
    }
    let key = [92u16, 0];
    let mut ptr = std::ptr::null_mut();
    let mut len = 0;
    if unsafe { VerQueryValueW(data.as_ptr().cast(), key.as_ptr(), &mut ptr, &mut len) } == 0
        || ptr.is_null()
        || (len as usize) < std::mem::size_of::<VS_FIXEDFILEINFO>()
    {
        return None;
    }
    let start = data.as_ptr() as usize;
    let pos = ptr as usize;
    let size = std::mem::size_of::<VS_FIXEDFILEINFO>();
    if pos < start || pos.checked_add(size)? > start.checked_add(data.len())? {
        return None;
    }
    // SAFETY: pointer lies inside the live version resource buffer; read_unaligned handles byte alignment.
    let info = unsafe { std::ptr::read_unaligned(ptr.cast::<VS_FIXEDFILEINFO>()) };
    if info.dwSignature != 0xfeef04bd {
        return None;
    }
    let (ms, ls) = (info.dwProductVersionMS, info.dwProductVersionLS);
    if ms == 0 && ls == 0 {
        return None;
    }
    let (a, b, c, d) = (ms >> 16, ms & 65535, ls >> 16, ls & 65535);
    Some(if d == 0 {
        format!("{a}.{b}.{c}")
    } else {
        format!("{a}.{b}.{c}.{d}")
    })
}
#[cfg(not(windows))]
fn version_resource(_: &Path) -> Option<String> {
    None
}
fn valid_version(v: &str) -> Option<String> {
    if v.len() <= 80
        && v.as_bytes().first().is_some_and(u8::is_ascii_digit)
        && v.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".+-_".contains(&b))
    {
        Some(v.into())
    } else {
        None
    }
}
fn passive_version(tool: &str, p: &Path) -> (Option<String>, String) {
    let parent = p.parent().unwrap_or(p);
    if matches!(tool, "go" | "dart") {
        let root = parent.parent().unwrap_or(parent);
        let file = root.join("VERSION");
        let file = if tool == "dart" {
            root.join("version")
        } else {
            file
        };
        if let Ok(b) = crate::fs::bounded_read(root, &file, 4096) {
            if let Ok(s) = std::str::from_utf8(&b) {
                if let Some(v) = s
                    .lines()
                    .next()
                    .and_then(|v| valid_version(v.trim().trim_start_matches("go")))
                {
                    return (Some(v), "SDK version file; executable not run".into());
                }
            }
        }
    }
    if tool == "flutter" {
        let file = parent.join("cache").join("flutter.version.json");
        if let Ok(b) = crate::fs::bounded_read(parent, &file, 1024 * 1024) {
            if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&b) {
                if let Some(v) = v["frameworkVersion"].as_str().and_then(valid_version) {
                    return (
                        Some(v),
                        "Flutter cached SDK metadata; wrapper not executed".into(),
                    );
                }
            }
        }
    }
    if tool == "npm" {
        let file = parent.join("node_modules").join("npm").join("package.json");
        if let Ok(b) = crate::fs::bounded_read(parent, &file, 1024 * 1024) {
            if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&b) {
                if v["name"] == "npm" {
                    if let Some(ver) = v["version"].as_str().and_then(valid_version) {
                        return (
                            Some(ver),
                            "Adjacent npm manifest; wrapper not executed".into(),
                        );
                    }
                }
            }
        }
    }
    if matches!(tool, "java" | "javac") {
        let p = parent.parent().unwrap_or(parent);
        if let Ok(b) = crate::fs::bounded_read(p, &p.join("release"), 256 * 1024) {
            if let Ok(s) = std::str::from_utf8(&b) {
                if let Some(v) = s
                    .lines()
                    .find_map(|l| l.strip_prefix("JAVA_VERSION="))
                    .and_then(|v| valid_version(v.trim_matches('"')))
                {
                    return (Some(v), "JDK release file; binary not executed".into());
                }
            }
        }
    }
    if matches!(tool, "rustc" | "cargo")
        && p.to_string_lossy()
            .to_ascii_lowercase()
            .contains(".cargo\\bin")
    {
        return (
            None,
            "Possible rustup proxy; active toolchain not verified".into(),
        );
    }
    if matches!(tool, "dotnet" | "py" | "rustup" | "rustc" | "cargo") {
        return (
            None,
            "Launcher/toolchain version not inferred from file metadata".into(),
        );
    }
    if let Some(v) = version_resource(p) {
        return (
            Some(v),
            "PE product version; executable not verified or run".into(),
        );
    }
    (
        None,
        "Path candidate; version unknown without trusted probe".into(),
    )
}
#[cfg(windows)]
fn native_architecture() -> Option<String> {
    use windows_sys::Win32::System::SystemInformation::{GetNativeSystemInfo, SYSTEM_INFO};
    let mut s: SYSTEM_INFO = unsafe { std::mem::zeroed() };
    unsafe { GetNativeSystemInfo(&mut s) };
    match unsafe { s.Anonymous.Anonymous.wProcessorArchitecture } {
        0 => Some("x86"),
        9 => Some("x64"),
        12 => Some("arm64"),
        5 => Some("arm"),
        _ => None,
    }
    .map(str::to_owned)
}
#[cfg(not(windows))]
fn native_architecture() -> Option<String> {
    Some(std::env::consts::ARCH.into())
}
#[cfg(windows)]
fn service_candidates() -> (Vec<Candidate>, bool) {
    use windows_sys::Win32::{
        Foundation::{GetLastError, ERROR_MORE_DATA},
        System::Services::*,
    };
    struct Handle(SC_HANDLE);
    impl Drop for Handle {
        fn drop(&mut self) {
            unsafe { CloseServiceHandle(self.0) };
        }
    }
    let h = unsafe {
        OpenSCManagerW(
            std::ptr::null(),
            std::ptr::null(),
            SC_MANAGER_ENUMERATE_SERVICE,
        )
    };
    if h.is_null() {
        return (vec![], false);
    }
    let h = Handle(h);
    // Aligned, initialized buffer. Native enumeration returns only service names and status.
    let mut buffer = vec![0u64; 32768];
    let mut resume = 0;
    let mut out = Vec::new();
    let mut complete = false;
    for _ in 0..4 {
        let (mut needed, mut count) = (0u32, 0u32);
        let bytes = buffer.len() * 8;
        let ok = unsafe {
            EnumServicesStatusExW(
                h.0,
                SC_ENUM_PROCESS_INFO,
                SERVICE_WIN32,
                SERVICE_STATE_ALL,
                buffer.as_mut_ptr().cast(),
                bytes as u32,
                &mut needed,
                &mut count,
                &mut resume,
                std::ptr::null(),
            )
        };
        let err = if ok == 0 {
            unsafe { GetLastError() }
        } else {
            0
        };
        if ok == 0 && err != ERROR_MORE_DATA {
            break;
        }
        let size = std::mem::size_of::<ENUM_SERVICE_STATUS_PROCESSW>();
        if (count as usize).checked_mul(size).is_none_or(|n| n > bytes) {
            break;
        }
        // SAFETY: API writes count entries into aligned buffer; check all string pointers before reading.
        let entries = unsafe {
            std::slice::from_raw_parts(
                buffer.as_ptr().cast::<ENUM_SERVICE_STATUS_PROCESSW>(),
                count as usize,
            )
        };
        let start = buffer.as_ptr() as usize;
        let end = start + bytes;
        for e in entries {
            let ptr = e.lpServiceName as usize;
            if ptr < start || ptr >= end || !ptr.is_multiple_of(2) {
                continue;
            }
            let max = ((end - ptr) / 2).min(256);
            let chars = unsafe { std::slice::from_raw_parts(e.lpServiceName, max) };
            let Some(n) = chars.iter().position(|c| *c == 0) else {
                continue;
            };
            let Ok(name) = String::from_utf16(&chars[..n]) else {
                continue;
            };
            let lower = name.to_ascii_lowercase();
            let Some(tool) = [
                "mysql",
                "mariadb",
                "postgresql",
                "redis",
                "apache",
                "nginx",
                "mongodb",
                "mongod",
                "com.docker.service",
            ]
            .into_iter()
            .find(|p| lower.starts_with(p)) else {
                continue;
            };
            if safe_name(&name).is_none() {
                continue;
            }
            let state = match e.ServiceStatusProcess.dwCurrentState {
                SERVICE_RUNNING => "running",
                SERVICE_STOPPED => "stopped",
                SERVICE_PAUSED => "paused",
                _ => "transition/unknown",
            };
            if out.len() >= 128 {
                return (out, false);
            }
            out.push(Candidate{tool:format!("service:{tool}"),path:format!("SCM:{name}"),architecture:None,version:None,evidence:format!("Windows service registration: {state}; product identity and binary version unverified"),wrapper:false})
        }
        if ok != 0 {
            complete = true;
            break;
        }
        if resume == 0 {
            break;
        }
    }
    (out, complete)
}
#[cfg(not(windows))]
fn service_candidates() -> (Vec<Candidate>, bool) {
    (vec![], false)
}

pub fn discover() -> Inventory {
    let now = Instant::now();
    let mut dirs = Vec::new();
    let mut seen = BTreeSet::new();
    let mut out = Inventory {
        native_architecture: native_architecture(),
        ..Default::default()
    };
    if let Some(path) = std::env::var_os("PATH") {
        for p in std::env::split_paths(&path).take(192) {
            add_dir(&mut dirs, &mut seen, p)
        }
    }
    for (env, sub) in [
        ("JAVA_HOME", "bin"),
        ("GOROOT", "bin"),
        ("ANDROID_HOME", "platform-tools"),
        ("ANDROID_SDK_ROOT", "platform-tools"),
        ("ANDROID_HOME", "cmdline-tools/latest/bin"),
        ("ANDROID_SDK_ROOT", "cmdline-tools/latest/bin"),
        ("FLUTTER_ROOT", "bin"),
        ("DOTNET_ROOT", ""),
        ("CARGO_HOME", "bin"),
        ("RUSTUP_HOME", ""),
        ("USERPROFILE", ".cargo/bin"),
        ("USERPROFILE", ".local/bin"),
        ("LOCALAPPDATA", "Programs/Python"),
        ("ProgramFiles", "nodejs"),
        ("ProgramFiles", "dotnet"),
        ("ProgramFiles", "Git/cmd"),
        ("ProgramFiles", "CMake/bin"),
        ("ProgramFiles", "Docker/Docker/resources/bin"),
    ] {
        if let Some(v) = std::env::var_os(env) {
            let p = PathBuf::from(v).join(sub);
            if env == "RUSTUP_HOME" {
                for d in children(&p.join("toolchains"), 16) {
                    add_dir(&mut dirs, &mut seen, d.join("bin"))
                }
            } else if sub == "Programs/Python" {
                for d in children(&p, 16) {
                    add_dir(&mut dirs, &mut seen, d)
                }
            } else {
                add_dir(&mut dirs, &mut seen, p)
            }
        }
    }
    if let Some(v) = std::env::var_os("USERPROFILE") {
        for p in children(&PathBuf::from(v).join(".rustup/toolchains"), 16) {
            add_dir(&mut dirs, &mut seen, p.join("bin"))
        }
    }
    let suffixes: &[&str] = if cfg!(windows) {
        &[".exe", ".cmd", ".bat", ".ps1"]
    } else {
        &[""]
    };
    let mut paths = BTreeSet::new();
    for dir in &dirs {
        for (tool, aliases) in TOOLS {
            for alias in *aliases {
                for suffix in suffixes {
                    let p = dir.join(format!("{alias}{suffix}"));
                    let Ok(m) = fs::symlink_metadata(&p) else {
                        continue;
                    };
                    if reparse(&m) || !m.is_file() {
                        continue;
                    }
                    let k = format!("{tool}:{}", p.to_string_lossy().to_ascii_lowercase());
                    if !paths.insert(k) {
                        continue;
                    }
                    if out.candidates.len() >= 512 {
                        out.truncated = true;
                        break;
                    }
                    let arch = pe_arch(&p);
                    let wrapper = !suffix.is_empty() && *suffix != ".exe";
                    let (version, evidence) = passive_version(tool, &p);
                    out.candidates.push(Candidate {
                        tool: tool.to_string(),
                        path: p.to_string_lossy().into_owned(),
                        architecture: arch,
                        version,
                        evidence,
                        wrapper,
                    });
                    if *tool == "dotnet" {
                        for sdk in children(&dir.join("sdk"), 32) {
                            if let Some(v) = sdk
                                .file_name()
                                .and_then(|s| s.to_str())
                                .and_then(valid_version)
                            {
                                if out.candidates.len() >= 512 {
                                    out.truncated = true;
                                    break;
                                }
                                out.candidates.push(Candidate {
                                    tool: "dotnet-sdk".into(),
                                    path: sdk.to_string_lossy().into_owned(),
                                    architecture: None,
                                    version: Some(v),
                                    evidence:
                                        "SDK directory name; active SDK/rollForward not verified"
                                            .into(),
                                    wrapper: false,
                                })
                            }
                        }
                    }
                    if *tool == "php" {
                        let ext = dir.join("ext");
                        if root_ok(&ext) {
                            if let Ok(items) = fs::read_dir(&ext) {
                                for entry in items.take(256).filter_map(Result::ok) {
                                    let p = entry.path();
                                    if !fs::symlink_metadata(&p)
                                        .is_ok_and(|m| m.is_file() && !reparse(&m))
                                    {
                                        continue;
                                    }
                                    let Some(n) = p
                                        .file_name()
                                        .and_then(|n| n.to_str())
                                        .and_then(|n| n.strip_prefix("php_"))
                                        .and_then(|n| n.strip_suffix(".dll"))
                                    else {
                                        continue;
                                    };
                                    if safe_name(n).is_none() {
                                        continue;
                                    }
                                    if out.candidates.len() >= 512 {
                                        out.truncated = true;
                                        break;
                                    }
                                    out.candidates.push(Candidate{tool:format!("ext-{n}"),path:p.to_string_lossy().into_owned(),architecture:pe_arch(&p),version:None,evidence:"Extension DLL present; activation/configuration/ABI not verified".into(),wrapper:false})
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let (services, complete) = service_candidates();
    out.service_scan_complete = complete;
    out.service_candidates = services.len();
    for c in services {
        if out.candidates.len() >= 512 {
            out.truncated = true;
            break;
        }
        out.candidates.push(c)
    }
    out.searched_dirs = dirs.len();
    out.truncated |= dirs.len() >= 256;
    out.elapsed_ms = now.elapsed().as_millis() as u64;
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_versions_and_pe_are_unknown() {
        assert!(valid_version("https://secret").is_none());
        assert!(valid_version("1.2.3").is_some());
        assert!(pe_arch(Path::new("nonexistent.exe")).is_none())
    }
}
