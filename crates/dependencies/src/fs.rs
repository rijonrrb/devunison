use crate::{manifests, model::*};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, Metadata, OpenOptions},
    io::Read,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
const MAX_FILE: u64 = 24 * 1024 * 1024;
const MAX_TOTAL: u64 = 64 * 1024 * 1024;
const MAX_DIRS: usize = 256;
const MAX_ENTRIES: usize = 16000;
const MAX_DEPTH: usize = 3;
const MAX_FILES: usize = 256;
pub(crate) fn reparse(m: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        m.file_attributes() & 0x400 != 0 || m.file_type().is_symlink()
    }
    #[cfg(not(windows))]
    {
        m.file_type().is_symlink()
    }
}
pub(crate) fn local_absolute(p: &Path) -> bool {
    if !p.is_absolute() {
        return false;
    }
    #[cfg(windows)]
    {
        use std::{
            os::windows::ffi::OsStrExt,
            path::{Component, Prefix},
        };
        let drive = match p.components().next() {
            Some(Component::Prefix(x)) => match x.kind() {
                Prefix::Disk(d) | Prefix::VerbatimDisk(d) => d,
                _ => return false,
            },
            _ => return false,
        };
        let root = PathBuf::from(format!("{}:\\", char::from(drive)));
        let mut w: Vec<u16> = root.as_os_str().encode_wide().collect();
        w.push(0);
        // SAFETY: NUL-terminated local drive root buffer.
        (unsafe { windows_sys::Win32::Storage::FileSystem::GetDriveTypeW(w.as_ptr()) }) == 3
    }
    #[cfg(not(windows))]
    {
        true
    }
}
fn path_without_links(p: &Path) -> bool {
    p.ancestors()
        .all(|x| x.as_os_str().is_empty() || fs::symlink_metadata(x).is_ok_and(|m| !reparse(&m)))
}
fn canonical_root(p: &Path) -> Result<PathBuf, Error> {
    if !local_absolute(p) || !path_without_links(p) || !p.is_dir() {
        return Err(Error::InvalidRoot);
    }
    let c = fs::canonicalize(p).map_err(|_| Error::InvalidRoot)?;
    if !local_absolute(&c) || c.parent().is_none() || c.components().count() < 2 {
        return Err(Error::InvalidRoot);
    }
    Ok(c)
}
#[cfg(windows)]
pub(crate) fn final_path(file: &File) -> Option<PathBuf> {
    use std::os::windows::{ffi::OsStringExt, io::AsRawHandle};
    use windows_sys::Win32::Storage::FileSystem::GetFinalPathNameByHandleW;
    let mut buf = vec![0u16; 32768];
    // SAFETY: live file handle and initialized output buffer.
    let n = unsafe {
        GetFinalPathNameByHandleW(file.as_raw_handle(), buf.as_mut_ptr(), buf.len() as u32, 0)
    } as usize;
    if n == 0 || n >= buf.len() {
        return None;
    }
    Some(PathBuf::from(std::ffi::OsString::from_wide(&buf[..n])))
}
#[cfg(windows)]
fn same_path(a: &Path, b: &Path) -> bool {
    a.as_os_str()
        .to_string_lossy()
        .eq_ignore_ascii_case(&b.as_os_str().to_string_lossy())
}
#[cfg(not(windows))]
fn same_path(a: &Path, b: &Path) -> bool {
    a == b
}
pub(crate) fn bounded_read(root: &Path, p: &Path, limit: u64) -> Result<Vec<u8>, &'static str> {
    let m = fs::symlink_metadata(p).map_err(|_| "unreadable")?;
    if reparse(&m) || !m.is_file() {
        return Err("linked_or_nonregular");
    }
    if m.len() > limit {
        return Err("too_large");
    }
    let c = fs::canonicalize(p).map_err(|_| "unreadable")?;
    if !c.starts_with(root) || !path_without_links(p) {
        return Err("unsafe_path");
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        opts.custom_flags(0x00200000);
    }
    let f = opts.open(p).map_err(|_| "unreadable")?;
    let m = f.metadata().map_err(|_| "unreadable")?;
    if reparse(&m) || !m.is_file() || m.len() > limit {
        return Err("linked_or_too_large");
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::Storage::FileSystem::{
            GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION,
        };
        let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: live handle and initialized output struct.
        if unsafe { GetFileInformationByHandle(f.as_raw_handle(), &mut info) } == 0
            || info.nNumberOfLinks != 1
        {
            return Err("linked_or_unverified_handle");
        }
        let resolved = final_path(&f).ok_or("unverified_handle")?;
        if !same_path(&resolved, &c) || !resolved.starts_with(root) {
            return Err("unsafe_handle");
        }
    }
    #[cfg(not(windows))]
    {
        if !same_path(&fs::canonicalize(p).map_err(|_| "unreadable")?, &c) {
            return Err("unsafe_path");
        }
    }
    let mut b = Vec::new();
    f.take(limit + 1)
        .read_to_end(&mut b)
        .map_err(|_| "unreadable")?;
    if b.len() as u64 > limit {
        return Err("too_large");
    }
    Ok(b)
}
fn format(name: &str) -> Option<&'static str> {
    match name {
        "package.json"
        | "package-lock.json"
        | "npm-shrinkwrap.json"
        | "composer.json"
        | "composer.lock"
        | "global.json"
        | "packages.lock.json"
        | "bun.lock" => Some("json"),
        "pyproject.toml"
        | "uv.lock"
        | "poetry.lock"
        | "Cargo.toml"
        | "Cargo.lock"
        | "rust-toolchain.toml"
        | "Pipfile"
        | "mise.toml"
        | "libs.versions.toml" => Some("toml"),
        "pnpm-lock.yaml"
        | "pnpm-workspace.yaml"
        | "pubspec.yaml"
        | "pubspec.lock"
        | "compose.yaml"
        | "compose.yml"
        | "docker-compose.yml"
        | "docker-compose.yaml"
        | "environment.yml"
        | "environment.yaml" => Some("yaml"),
        "pom.xml" | "Directory.Build.props" | "Directory.Packages.props" => Some("xml"),
        "requirements.txt"
        | "requirements-dev.txt"
        | "go.mod"
        | "go.sum"
        | "go.work"
        | "Gemfile"
        | "Gemfile.lock"
        | "CMakeLists.txt"
        | "build.gradle"
        | "build.gradle.kts"
        | "settings.gradle"
        | "settings.gradle.kts"
        | "gradle-wrapper.properties"
        | "gradle.lockfile"
        | "Dockerfile"
        | "yarn.lock"
        | ".nvmrc"
        | ".node-version"
        | ".python-version"
        | ".ruby-version"
        | ".tool-versions"
        | "rust-toolchain"
        | "bun.lockb"
        | "Pipfile.lock"
        | "vcpkg.json"
        | "conanfile.txt"
        | "conanfile.py"
        | "Package.swift"
        | "Package.resolved" => Some("text"),
        n if n.ends_with(".csproj") || n.ends_with(".fsproj") || n.ends_with(".vbproj") => {
            Some("xml")
        }
        _ => None,
    }
}
fn skip_dir(name: &str) -> bool {
    name.starts_with('.')
        || matches!(
            name.to_ascii_lowercase().as_str(),
            "node_modules"
                | "vendor"
                | "target"
                | "dist"
                | "build"
                | "venv"
                | "env"
                | "__pycache__"
                | "obj"
                | "bin"
                | "coverage"
                | "packages-cache"
                | "public"
                | "assets"
                | "storage"
                | "logs"
        )
}
fn relative(root: &Path, p: &Path) -> String {
    p.strip_prefix(root)
        .unwrap_or(p)
        .to_string_lossy()
        .replace('\\', "/")
}
pub fn analyze(root: &Path) -> Result<Analysis, Error> {
    let now = Instant::now();
    let root = canonical_root(root)?;
    let mut a = Analysis {
        root: root.to_string_lossy().into_owned(),
        ..Default::default()
    };
    let mut todo = std::collections::VecDeque::from([(root.clone(), 0usize)]);
    let (mut dirs, mut entries, mut total) = (0usize, 0usize, 0u64);
    while let Some((dir, depth)) = todo.pop_front() {
        if dirs >= MAX_DIRS
            || entries >= MAX_ENTRIES
            || a.files.len() >= MAX_FILES
            || total >= MAX_TOTAL
            || now.elapsed() > Duration::from_secs(8)
        {
            a.truncated = true;
            break;
        }
        dirs += 1;
        if !path_without_links(&dir) || !fs::canonicalize(&dir).is_ok_and(|p| p.starts_with(&root))
        {
            issue(
                &mut a,
                &relative(&root, &dir),
                "unsafe_directory",
                "review",
                "Linked or inaccessible directory skipped.",
            );
            continue;
        }
        let mut list = match fs::read_dir(&dir) {
            Ok(it) => it
                .take(MAX_ENTRIES - entries + 1)
                .filter_map(Result::ok)
                .collect::<Vec<_>>(),
            Err(_) => {
                issue(
                    &mut a,
                    &relative(&root, &dir),
                    "unreadable_directory",
                    "review",
                    "Directory could not be inspected.",
                );
                continue;
            }
        };
        list.sort_by_key(|e| e.file_name());
        let module = if dir == root {
            ".".into()
        } else {
            relative(&root, &dir)
        };
        for entry in list {
            entries += 1;
            if entries > MAX_ENTRIES
                || a.files.len() >= MAX_FILES
                || now.elapsed() > Duration::from_secs(8)
            {
                a.truncated = true;
                break;
            }
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            // Avoid expensive metadata calls for ordinary non-manifest files. All traversed directories and read manifests still use no-link verification.
            if entry.file_type().is_ok_and(|t| t.is_file())
                && format(&name).is_none()
                && !matches!(
                    name.as_str(),
                    ".npmrc"
                        | ".yarnrc.yml"
                        | ".env"
                        | ".env.local"
                        | "auth.json"
                        | "settings.xml"
                        | "artisan"
                )
            {
                continue;
            }
            let p = entry.path();
            let Ok(m) = fs::symlink_metadata(&p) else {
                continue;
            };
            if reparse(&m) {
                if format(&name).is_some() || m.is_dir() {
                    issue(
                        &mut a,
                        &module,
                        "linked_entry",
                        "review",
                        "Linked manifest or directory skipped.",
                    )
                }
                continue;
            }
            if m.is_dir() {
                if depth < MAX_DEPTH && !skip_dir(&name) {
                    todo.push_back((p, depth + 1))
                }
                continue;
            }
            if matches!(
                name.as_str(),
                ".npmrc" | ".yarnrc.yml" | ".env" | ".env.local" | "auth.json" | "settings.xml"
            ) {
                if name != ".env" && name != ".env.local" {
                    issue(&mut a,&module,"external_config","review","Tool configuration exists; contents not read. Review registries, plugins and credentials separately.")
                }
                continue;
            }
            if name == "artisan" && m.is_file() && a.artisan_modules.len() < 256 {
                a.artisan_modules.push(module.clone());
                continue;
            }
            let Some(fmt) = format(&name) else { continue };
            let rel = relative(&root, &p);

            let limit = MAX_FILE.min(MAX_TOTAL.saturating_sub(total));
            let mut file = Manifest {
                path: rel.clone(),
                format: fmt.into(),
                status: "unreadable".into(),
                bytes: m.len(),
                sha256: None,
            };
            match bounded_read(&root, &p, limit) {
                Ok(b) => {
                    total += b.len() as u64;
                    file.bytes = b.len() as u64;
                    file.sha256 = Some(format!("{:x}", Sha256::digest(&b)));
                    match std::str::from_utf8(&b) {
                        Ok(s) => {
                            file.status = manifests::parse(
                                &mut a,
                                &module,
                                &name,
                                &rel,
                                s.trim_start_matches('\u{feff}'),
                            )
                            .into()
                        }
                        Err(_) => {
                            file.status = "unsupported_encoding".into();
                            issue(
                                &mut a,
                                &module,
                                "encoding",
                                "review",
                                "Manifest is binary or not UTF-8; no execution attempted.",
                            )
                        }
                    }
                }
                Err(e) => {
                    file.status = e.into();
                    issue(
                        &mut a,
                        &module,
                        "read_limit",
                        "review",
                        "Manifest was unreadable, linked, or exceeded a scan limit.",
                    )
                }
            }
            a.files.push(file)
        }
    }
    a.files.sort_by(|a, b| a.path.cmp(&b.path));
    a.requirements
        .sort_by(|a, b| (&a.module, &a.name, &a.source).cmp(&(&b.module, &b.name, &b.source)));
    a.requirements.dedup();
    a.frameworks.sort();
    a.frameworks.dedup();
    // Lock-file adjacency is evidence, not a replacement for the ecosystem resolver.
    let mut names = std::collections::BTreeMap::<(&str, &str), Vec<&str>>::new();
    for row in &a.locked {
        names
            .entry((&row.source, &row.name))
            .or_default()
            .push(&row.locator)
    }
    let exact_sources: std::collections::BTreeSet<_> =
        a.edges.iter().map(|e| e.source.clone()).collect();
    for row in &a.locked {
        if exact_sources.contains(&row.source)
            || row.source.ends_with("Cargo.lock")
            || row.source.ends_with("packages.lock.json")
        {
            continue;
        }
        for dependency in &row.dependencies {
            if a.edges.len() >= 30000 {
                a.truncated = true;
                break;
            }
            let matches = names.get(&(row.source.as_str(), dependency.as_str()));
            let (candidate, status) = match matches {
                Some(v) if v.len() == 1 => (Some(v[0].to_owned()), "unique_candidate"),
                Some(_) => (None, "ambiguous"),
                None => (None, "unresolved"),
            };
            a.edges.push(GraphEdge {
                source: row.source.clone(),
                from: row.locator.clone(),
                dependency: dependency.clone(),
                candidate,
                status: status.into(),
            });
        }
    }
    a.installed = crate::installed::inspect(&root, &a);
    (a.lock_installed, a.lock_installed_partial) = crate::installed::inspect_lock(&root, &a);
    a.elapsed_ms = now.elapsed().as_millis() as u64;
    if a.truncated {
        issue(&mut a,".","scan_limit","review","Analysis reached a bounded scan limit. Select a narrower workspace for a complete local inspection.")
    }
    Ok(a)
}
