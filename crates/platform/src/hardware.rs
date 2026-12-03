use devunison_core::compatibility::Hardware;
#[cfg(any(windows, test))]
use devunison_core::compatibility::{Cpu, Gpu, Volume};
#[cfg(any(windows, test))]
use serde::Deserialize;
use std::time::Instant;

pub fn scan() -> Hardware {
    let start = Instant::now();
    let mut h = Hardware {
        os: std::env::consts::OS.into(),
        process_arch: std::env::consts::ARCH.into(),
        ..Default::default()
    };
    #[cfg(windows)]
    windows_scan(&mut h);
    #[cfg(not(windows))]
    h.warnings
        .push("Native hardware adapter not implemented on this platform.".into());
    h.scanned_at_unix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    h.scan_ms = start.elapsed().as_millis().try_into().unwrap_or(u64::MAX);
    h
}
#[cfg(any(windows, test))]
#[derive(Deserialize, Default)]
#[serde(default)]
struct CimCpu {
    name: Option<String>,
    architecture: Option<u32>,
    cores: Option<u32>,
    threads: Option<u32>,
    virtualization: Option<bool>,
    slat: Option<bool>,
}
#[cfg(any(windows, test))]
#[derive(Deserialize, Default)]
#[serde(default)]
struct CimGpu {
    name: Option<String>,
    driver: Option<String>,
}
#[cfg(any(windows, test))]
#[derive(Deserialize, Default)]
#[serde(default)]
struct CimVolume {
    id: Option<String>,
    total_bytes: Option<u64>,
    free_bytes: Option<u64>,
}
#[cfg(any(windows, test))]
#[derive(Deserialize, Default)]
#[serde(default)]
struct Cim {
    os_name: Option<String>,
    os_build: Option<u32>,
    workstation: Option<bool>,
    cpu: Vec<CimCpu>,
    gpus: Vec<CimGpu>,
    volumes: Vec<CimVolume>,
    hypervisor: Option<bool>,
    wsl_feature: Option<bool>,
    vm_platform: Option<bool>,
    wsl_version: Option<String>,
    warnings: Vec<String>,
}
#[cfg(any(windows, test))]
fn arch(code: u32) -> Option<String> {
    match code {
        0 => Some("x86"),
        9 => Some("x64"),
        12 => Some("arm64"),
        5 => Some("arm"),
        _ => None,
    }
    .map(str::to_owned)
}
#[cfg(any(windows, test))]
fn all_flags<I: Iterator<Item = Option<bool>>>(values: I) -> Option<bool> {
    let a: Vec<_> = values.collect();
    if a.is_empty() || a.iter().any(Option::is_none) {
        None
    } else {
        Some(a.iter().all(|x| *x == Some(true)))
    }
}
#[cfg(any(windows, test))]
fn sum_counts<I: Iterator<Item = Option<u32>>>(values: I) -> Option<u32> {
    let mut count = 0u32;
    let mut any = false;
    for n in values {
        count = count.checked_add(n?)?;
        any = true
    }
    if any && count > 0 {
        Some(count)
    } else {
        None
    }
}
#[cfg(any(windows, test))]
fn merge_cim(h: &mut Hardware, c: Cim) {
    h.os_name = c.os_name;
    h.os_build = c.os_build;
    h.workstation = c.workstation;
    h.hypervisor = c.hypervisor;
    h.wsl_feature = c.wsl_feature;
    h.vm_platform = c.vm_platform;
    h.wsl_version = c.wsl_version;
    h.cpu = Cpu {
        name: c.cpu.first().and_then(|x| x.name.clone()),
        architecture: c.cpu.first().and_then(|x| x.architecture).and_then(arch),
        cores: sum_counts(c.cpu.iter().map(|x| x.cores)),
        threads: sum_counts(c.cpu.iter().map(|x| x.threads)),
        virtualization: all_flags(c.cpu.iter().map(|x| x.virtualization)),
        slat: all_flags(c.cpu.iter().map(|x| x.slat)),
        ..Default::default()
    };
    h.volumes = c
        .volumes
        .into_iter()
        .filter_map(|v| {
            let id = v.id?;
            let bytes = id.as_bytes();
            if bytes.len() != 2 || !bytes[0].is_ascii_uppercase() || bytes[1] != b':' {
                return None;
            }
            let total = v.total_bytes?;
            let free = v.free_bytes?;
            if total == 0 || free > total {
                return None;
            }
            Some(Volume {
                id,
                total_bytes: total,
                free_bytes: free,
                caller_verified: false,
            })
        })
        .collect();
    h.volumes.sort_by(|a, b| a.id.cmp(&b.id));
    h.volumes.dedup_by(|a, b| a.id == b.id);
    for g in c.gpus {
        if let Some(name) = g.name {
            if let Some(existing) = h
                .gpus
                .iter_mut()
                .find(|x| x.name.eq_ignore_ascii_case(&name))
            {
                existing.driver = g.driver;
            } else {
                h.gpus.push(Gpu {
                    name,
                    driver: g.driver,
                    source: "CIM (VRAM unknown)".into(),
                    ..Default::default()
                })
            }
        }
    }
    h.warnings.extend(c.warnings);
}
#[cfg(windows)]
fn windows_scan(h: &mut Hardware) {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    // SAFETY: initialized buffer with correct size; API writes only this live buffer.
    let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    m.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    if unsafe { GlobalMemoryStatusEx(&mut m) } != 0 && m.ullTotalPhys > 0 {
        h.total_memory = Some(m.ullTotalPhys);
        h.available_memory = Some(m.ullAvailPhys.min(m.ullTotalPhys));
    } else {
        h.warnings.push("Native memory query failed.".into())
    }
    let mut installed_kib = 0u64;
    if unsafe {
        windows_sys::Win32::System::SystemInformation::GetPhysicallyInstalledSystemMemory(
            &mut installed_kib,
        )
    } != 0
    {
        h.installed_memory = installed_kib
            .checked_mul(1024)
            .filter(|n| *n > 0 && h.total_memory.is_none_or(|visible| *n >= visible));
    }
    match dxgi() {
        Ok(g) => {
            h.gpus = g;
            h.gpu_enumerated = true
        }
        Err(()) => h
            .warnings
            .push("DXGI GPU enumeration incomplete; VRAM may be unknown.".into()),
    }
    if let Some(system) = system_directory() {
        let ps = system
            .join("WindowsPowerShell")
            .join("v1.0")
            .join("powershell.exe");
        match run_bounded(
            &ps,
            &[
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                include_str!("hardware.ps1"),
            ],
            25,
        )
        .and_then(|raw| serde_json::from_str::<Cim>(&raw).map_err(|_| ()))
        {
            Ok(c) => merge_cim(h, c),
            Err(()) => h
                .warnings
                .push("Windows CIM probe unavailable or timed out; some facts are unknown.".into()),
        }
        // Only probe an already detected WSL installation; never invoke install/update or launch a distro.
        if h.wsl_version.is_some() {
            let exe = system.join("wsl.exe");
            if exe.is_file() {
                if let Ok(raw) = run_bounded(&exe, &["--version"], 5) {
                    (h.wsl_cli_version, h.wsl_kernel_version) = parse_wsl_versions(&raw);
                }
            }
        }
        let smi = system.join("nvidia-smi.exe");
        if h.gpus.iter().any(|g| g.vendor == Some(0x10de)) && smi.is_file() {
            if let Ok(raw) = run_bounded(
                &smi,
                &[
                    "--query-gpu=name,driver_version,compute_cap",
                    "--format=csv,noheader,nounits",
                ],
                5,
            ) {
                for line in raw.lines() {
                    let parts: Vec<_> = line.split(',').map(str::trim).collect();
                    if parts.len() != 3 {
                        continue;
                    }
                    for g in h.gpus.iter_mut().filter(|g| {
                        g.vendor == Some(0x10de) && g.name.eq_ignore_ascii_case(parts[0])
                    }) {
                        g.driver = Some(parts[1].into());
                        if valid_version(parts[2]) {
                            g.compute_capability = Some(parts[2].into())
                        }
                    }
                }
            }
            if let Ok(raw) = run_bounded(&smi, &[], 5) {
                if let Some(v) = raw
                    .split("CUDA Version:")
                    .nth(1)
                    .and_then(|s| s.split_whitespace().next())
                    .filter(|v| valid_version(v))
                {
                    for g in h.gpus.iter_mut().filter(|g| g.vendor == Some(0x10de)) {
                        g.cuda_driver_max = Some(v.into())
                    }
                }
            }
        }
    } else {
        h.warnings
            .push("System directory could not be resolved.".into())
    }
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    if matches!(h.cpu.architecture.as_deref(), Some("x64" | "x86")) {
        h.cpu.sse2 = Some(std::is_x86_feature_detected!("sse2"));
        h.cpu.sse42 = Some(std::is_x86_feature_detected!("sse4.2"));
        h.cpu.avx2 = Some(std::is_x86_feature_detected!("avx2"));
    }
    // Free bytes available to the current caller accounts for volume quotas.
    for volume in &mut h.volumes {
        let mut root: Vec<u16> = format!("{}\\", volume.id).encode_utf16().collect();
        root.push(0);
        let (mut available, mut total, mut free) = (0u64, 0u64, 0u64);
        let ok = unsafe {
            windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(
                root.as_ptr(),
                &mut available,
                &mut total,
                &mut free,
            )
        };
        if ok != 0 {
            volume.free_bytes = available.min(volume.total_bytes);
            volume.caller_verified = true;
        } else {
            h.warnings.push(format!(
                "Caller-available quota could not be verified for {}.",
                volume.id
            ));
        }
    }
}
#[cfg(windows)]
fn valid_version(v: &str) -> bool {
    !v.is_empty()
        && v.len() < 32
        && v.split('.')
            .all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}
#[cfg(windows)]
fn system_directory() -> Option<std::path::PathBuf> {
    use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;
    let mut buf = [0u16; 32768];
    let n = unsafe { GetSystemDirectoryW(buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if n == 0 || n >= buf.len() {
        return None;
    }
    use std::os::windows::ffi::OsStringExt;
    Some(std::path::PathBuf::from(std::ffi::OsString::from_wide(
        &buf[..n],
    )))
}
#[cfg(windows)]
fn run_bounded(exe: &std::path::Path, args: &[&str], seconds: u64) -> Result<String, ()> {
    use std::{
        io::Read,
        os::windows::process::CommandExt,
        process::{Command, Stdio},
        time::Duration,
    };
    let mut command = Command::new(exe);
    if let Some(dir) = exe.parent() {
        command.current_dir(dir);
        if exe.file_name().is_some_and(|n| n == "powershell.exe") {
            command.env("PSModulePath", dir.join("Modules"));
        }
    }
    let mut child = command
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .creation_flags(0x08000000)
        .spawn()
        .map_err(|_| ())?;
    let stdout = child.stdout.take().ok_or(())?;
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let mut b = Vec::new();
        let r = stdout.take(1024 * 1024 + 1).read_to_end(&mut b).map(|_| b);
        let _ = tx.send(r);
    });
    let deadline = Instant::now() + Duration::from_secs(seconds);
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break,
            Ok(Some(_)) => return Err(()),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(50)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(());
            }
        }
    }
    let b = rx
        .recv_timeout(Duration::from_secs(1))
        .map_err(|_| ())?
        .map_err(|_| ())?;
    if b.len() > 1024 * 1024 {
        return Err(());
    }
    decode_output(&b)
}
#[cfg(any(windows, test))]
fn decode_output(b: &[u8]) -> Result<String, ()> {
    let utf16 = b.starts_with(&[255, 254])
        || (b.len() >= 4
            && b.len().is_multiple_of(2)
            && b.iter()
                .skip(1)
                .step_by(2)
                .take(64)
                .filter(|x| **x == 0)
                .count()
                > b.len().min(128) / 8);
    if utf16 {
        let data = if b.starts_with(&[255, 254]) {
            &b[2..]
        } else {
            b
        };
        if !data.len().is_multiple_of(2) {
            return Err(());
        }
        String::from_utf16(
            &data
                .as_chunks::<2>()
                .0
                .iter()
                .map(|p| u16::from_le_bytes([p[0], p[1]]))
                .collect::<Vec<_>>(),
        )
        .map_err(|_| ())
    } else {
        String::from_utf8(b.to_vec()).map_err(|_| ())
    }
}
#[cfg(any(windows, test))]
fn parse_wsl_versions(raw: &str) -> (Option<String>, Option<String>) {
    let version = |key: &str| {
        raw.lines().find_map(|line| {
            let v = line.trim().strip_prefix(key)?.trim();
            if v.len() <= 64
                && !v.is_empty()
                && v.as_bytes()[0].is_ascii_digit()
                && v.bytes()
                    .all(|b| b.is_ascii_digit() || b == b'.' || b == b'-')
                && v.contains('.')
            {
                Some(v.to_owned())
            } else {
                None
            }
        })
    };
    (version("WSL version:"), version("Kernel version:"))
}
#[cfg(windows)]
fn dxgi() -> Result<Vec<Gpu>, ()> {
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory1, IDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_ERROR_NOT_FOUND,
    };
    // SAFETY: DXGI factory returns reference-counted COM interfaces. GetDesc1 returns an owned value.
    let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1() }.map_err(|_| ())?;
    let mut out = Vec::new();
    for i in 0..64 {
        let adapter = match unsafe { factory.EnumAdapters1(i) } {
            Ok(a) => a,
            Err(e) if e.code() == DXGI_ERROR_NOT_FOUND => return Ok(out),
            Err(_) => return Err(()),
        };
        let d = unsafe { adapter.GetDesc1() }.map_err(|_| ())?;
        if d.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
            continue;
        }
        let name = String::from_utf16_lossy(
            &d.Description[..d
                .Description
                .iter()
                .position(|x| *x == 0)
                .unwrap_or(d.Description.len())],
        );
        use windows::Win32::Graphics::{
            Direct3D::{
                D3D_DRIVER_TYPE_UNKNOWN, D3D_FEATURE_LEVEL, D3D_FEATURE_LEVEL_10_0,
                D3D_FEATURE_LEVEL_10_1, D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_11_1,
                D3D_FEATURE_LEVEL_9_1, D3D_FEATURE_LEVEL_9_2, D3D_FEATURE_LEVEL_9_3,
            },
            Direct3D11::{D3D11CreateDevice, D3D11_CREATE_DEVICE_FLAG, D3D11_SDK_VERSION},
        };
        let mut level = D3D_FEATURE_LEVEL(0);
        let levels = [
            D3D_FEATURE_LEVEL_11_1,
            D3D_FEATURE_LEVEL_11_0,
            D3D_FEATURE_LEVEL_10_1,
            D3D_FEATURE_LEVEL_10_0,
            D3D_FEATURE_LEVEL_9_3,
            D3D_FEATURE_LEVEL_9_2,
            D3D_FEATURE_LEVEL_9_1,
        ];
        // SAFETY: query-only call, no device or context created; output points to a live feature-level value.
        let result = unsafe {
            D3D11CreateDevice(
                &adapter,
                D3D_DRIVER_TYPE_UNKNOWN,
                Default::default(),
                D3D11_CREATE_DEVICE_FLAG(0),
                Some(&levels),
                D3D11_SDK_VERSION,
                None,
                Some(&mut level),
                None,
            )
        };
        let d3d11_feature_level = if result.is_ok() {
            match level {
                D3D_FEATURE_LEVEL_11_1 => Some("11_1"),
                D3D_FEATURE_LEVEL_11_0 => Some("11_0"),
                D3D_FEATURE_LEVEL_10_1 => Some("10_1"),
                D3D_FEATURE_LEVEL_10_0 => Some("10_0"),
                D3D_FEATURE_LEVEL_9_3 => Some("9_3"),
                D3D_FEATURE_LEVEL_9_2 => Some("9_2"),
                D3D_FEATURE_LEVEL_9_1 => Some("9_1"),
                _ => None,
            }
            .map(str::to_owned)
        } else {
            None
        };
        use windows::Win32::Graphics::{
            Direct3D::{D3D_FEATURE_LEVEL_12_0, D3D_FEATURE_LEVEL_12_1, D3D_FEATURE_LEVEL_12_2},
            Direct3D12::{D3D12CreateDevice, ID3D12Device},
        };
        // SAFETY: documented NULL output query; no D3D12 device allocated. Failure remains unknown.
        let d3d12_feature_level = [
            (D3D_FEATURE_LEVEL_12_2, "12_2"),
            (D3D_FEATURE_LEVEL_12_1, "12_1"),
            (D3D_FEATURE_LEVEL_12_0, "12_0"),
            (D3D_FEATURE_LEVEL_11_1, "11_1"),
            (D3D_FEATURE_LEVEL_11_0, "11_0"),
        ]
        .into_iter()
        .find_map(|(level, label)| {
            unsafe { D3D12CreateDevice::<_, ID3D12Device>(&adapter, level, std::ptr::null_mut()) }
                .ok()
                .map(|_| label.to_owned())
        });
        out.push(Gpu {
            name,
            dedicated_bytes: Some(d.DedicatedVideoMemory as u64),
            shared_bytes: Some(d.SharedSystemMemory as u64),
            vendor: Some(d.VendorId),
            d3d11_feature_level,
            d3d12_feature_level,
            source: "DXGI (64-bit capacity)".into(),
            ..Default::default()
        });
    }
    Err(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_volumes_and_unknown_cpu_are_safe() {
        let mut h = Hardware::default();
        let c:Cim=serde_json::from_str(r#"{"cpu":[{"architecture":99,"cores":4,"threads":8},{"architecture":99,"cores":4}],"volumes":[{"id":"E:","total_bytes":100,"free_bytes":50},{"id":"../x","total_bytes":100,"free_bytes":50},{"id":"D:","total_bytes":10,"free_bytes":20}]}"#).unwrap();
        merge_cim(&mut h, c);
        assert_eq!(h.volumes.len(), 1);
        assert_eq!(h.cpu.cores, Some(8));
        assert_eq!(h.cpu.threads, None);
        assert_eq!(h.cpu.architecture, None)
    }
    #[test]
    fn dxgi_memory_not_overwritten_by_cim() {
        let mut h = Hardware {
            gpus: vec![Gpu {
                name: "GPU".into(),
                dedicated_bytes: Some(12 * 1024 * 1024 * 1024),
                ..Default::default()
            }],
            ..Default::default()
        };
        merge_cim(
            &mut h,
            serde_json::from_str(r#"{"gpus":[{"name":"gpu","driver":"123"}]}"#).unwrap(),
        );
        assert_eq!(h.gpus[0].dedicated_bytes, Some(12 * 1024 * 1024 * 1024));
        assert_eq!(h.gpus[0].driver.as_deref(), Some("123"))
    }
    #[test]
    fn wsl_utf16_and_localized_unknown() {
        let text = "WSL version: 3.0.5.0\r\nKernel version: 6.18.58.1-1\r\n";
        let bytes: Vec<_> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert_eq!(decode_output(&bytes).unwrap(), text);
        assert_eq!(
            parse_wsl_versions(text),
            (Some("3.0.5.0".into()), Some("6.18.58.1-1".into()))
        );
        assert_eq!(parse_wsl_versions("WSL-Version: 3.0.5"), (None, None));
    }
}
