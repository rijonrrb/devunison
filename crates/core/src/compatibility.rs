use serde::{Deserialize, Serialize};
pub const GIB: u64 = 1024 * 1024 * 1024;
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cpu {
    pub name: Option<String>,
    pub architecture: Option<String>,
    pub cores: Option<u32>,
    pub threads: Option<u32>,
    pub virtualization: Option<bool>,
    pub slat: Option<bool>,
    pub sse2: Option<bool>,
    pub sse42: Option<bool>,
    pub avx2: Option<bool>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gpu {
    pub name: String,
    pub dedicated_bytes: Option<u64>,
    pub shared_bytes: Option<u64>,
    pub driver: Option<String>,
    pub vendor: Option<u32>,
    pub cuda_driver_max: Option<String>,
    pub compute_capability: Option<String>,
    pub d3d11_feature_level: Option<String>,
    pub d3d12_feature_level: Option<String>,
    pub source: String,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Volume {
    pub id: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
    pub caller_verified: bool,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hardware {
    pub os: String,
    pub process_arch: String,
    pub os_name: Option<String>,
    pub os_build: Option<u32>,
    pub workstation: Option<bool>,
    pub cpu: Cpu,
    pub installed_memory: Option<u64>,
    pub total_memory: Option<u64>,
    pub available_memory: Option<u64>,
    pub gpus: Vec<Gpu>,
    pub gpu_enumerated: bool,
    pub volumes: Vec<Volume>,
    pub hypervisor: Option<bool>,
    pub wsl_feature: Option<bool>,
    pub vm_platform: Option<bool>,
    pub wsl_version: Option<String>,
    pub wsl_cli_version: Option<String>,
    pub wsl_kernel_version: Option<String>,
    pub warnings: Vec<String>,
    pub scan_ms: u64,
    pub scanned_at_unix: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Compatible,
    Limited,
    Incompatible,
    Unknown,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub source: String,
    pub reviewed: String,
    pub scope: String,
    pub windows_only: bool,
    pub macos_only: bool,
    pub x64_only: bool,
    pub min_build: Option<u32>,
    pub ram_gib: Option<u64>,
    pub recommended_ram_gib: Option<u64>,
    pub disk_gib: Option<u64>,
    pub recommended_disk_gib: Option<u64>,
    pub disk_basis: String,
    pub virtualization: bool,
    pub slat: bool,
    pub wsl2: bool,
    pub gpu_gib: Option<u64>,
    pub nvidia: bool,
    pub manual: Vec<String>,
    pub alternative: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct Check {
    pub label: String,
    pub status: Status,
    pub actual: String,
    pub requirement: String,
    pub basis: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct Assessment {
    pub id: String,
    pub status: Status,
    pub checks: Vec<Check>,
    pub alternative: String,
}
pub fn profiles() -> Result<Vec<Profile>, serde_json::Error> {
    serde_json::from_str(include_str!("../../../catalog/requirements-v1.json"))
}
fn check(label: &str, status: Status, actual: String, requirement: String, basis: &str) -> Check {
    Check {
        label: label.into(),
        status,
        actual,
        requirement,
        basis: basis.into(),
    }
}
fn threshold(label: &str, value: Option<u64>, min: u64, basis: &str, advisory: bool) -> Check {
    let status = match value {
        None => Status::Unknown,
        Some(n) if n >= min => Status::Compatible,
        Some(_) if advisory => Status::Limited,
        _ => Status::Incompatible,
    };
    check(
        label,
        status,
        value
            .map(|n| format!("{:.2} GiB", n as f64 / GIB as f64))
            .unwrap_or("Unknown".into()),
        format!("{:.1} GiB", min as f64 / GIB as f64),
        basis,
    )
}
fn flag(label: &str, value: Option<bool>, req: &str) -> Check {
    check(
        label,
        match value {
            Some(true) => Status::Compatible,
            Some(false) => Status::Limited,
            None => Status::Unknown,
        },
        match value {
            Some(true) => "Yes",
            Some(false) => "No",
            None => "Unknown",
        }
        .into(),
        req.into(),
        "Official prerequisite",
    )
}
fn version_at_least(raw: &str, expected: [u32; 3]) -> Option<bool> {
    let parts = raw
        .split('.')
        .map(str::parse::<u32>)
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    if parts.len() < 3 {
        return None;
    }
    Some([parts[0], parts[1], parts[2]] >= expected)
}
pub fn assess(h: &Hardware, p: &Profile, volume: Option<&str>, extra_mib: u64) -> Assessment {
    let mut c = Vec::new();
    let os_known = matches!(h.os.as_str(), "windows" | "macos" | "linux");
    let platform = if !os_known || (!p.windows_only && !p.macos_only) {
        Status::Unknown
    } else if (p.windows_only && h.os != "windows") || (p.macos_only && h.os != "macos") {
        Status::Incompatible
    } else {
        Status::Compatible
    };
    c.push(check(
        "Platform",
        platform,
        h.os.clone(),
        if p.windows_only {
            "Windows"
        } else if p.macos_only {
            "macOS"
        } else {
            "Profile scope"
        }
        .into(),
        "Official / profile scope",
    ));
    if p.x64_only {
        c.push(check(
            "Native CPU architecture",
            match h.cpu.architecture.as_deref() {
                Some("x64") => Status::Compatible,
                Some("arm64" | "x86") => Status::Incompatible,
                _ => Status::Unknown,
            },
            h.cpu.architecture.clone().unwrap_or("Unknown".into()),
            "x64".into(),
            "Profile scope",
        ))
    }
    if p.id == "godot-editor" && h.cpu.architecture.as_deref() == Some("x64") {
        c.push(flag(
            "SSE4.2 instruction support",
            h.cpu.sse42,
            "Required for native x64 editor",
        ));
    }
    if p.id == "unity-6" && h.cpu.architecture.as_deref() == Some("x64") {
        c.push(flag(
            "SSE2 instruction support",
            h.cpu.sse2,
            "Required for native x64 editor",
        ));
    }
    if p.id == "wsl-os" {
        c.push(check(
            "Native architecture",
            match h.cpu.architecture.as_deref() {
                Some("x64" | "arm64") => Status::Compatible,
                Some("x86" | "arm") => Status::Incompatible,
                _ => Status::Unknown,
            },
            h.cpu.architecture.clone().unwrap_or("Unknown".into()),
            "x64 or ARM64".into(),
            "Profile scope",
        ));
    }
    if let Some(b) = p.min_build {
        let b = if p.id == "docker-wsl" && h.os_build.is_some_and(|n| n >= 22000) {
            22631
        } else {
            b
        };
        c.push(check(
            "Windows build",
            match h.os_build {
                Some(n) if n >= b => Status::Compatible,
                Some(_) => Status::Incompatible,
                None => Status::Unknown,
            },
            h.os_build
                .map(|x| x.to_string())
                .unwrap_or("Unknown".into()),
            format!("Build {b} or newer; lifecycle separate"),
            "Official minimum",
        ))
    }
    if let Some(n) = p.ram_gib {
        c.push(threshold(
            "Installed RAM",
            h.installed_memory.or(h.total_memory),
            n.saturating_mul(GIB),
            if h.installed_memory.is_some() {
                "Official minimum"
            } else {
                "Official minimum; OS-visible RAM fallback only"
            },
            h.installed_memory.is_none(),
        ))
    }
    if let Some(n) = p.ram_gib {
        if let Some(available) = h.available_memory {
            if available < n.saturating_mul(GIB) {
                c.push(threshold(
                    "Currently available RAM",
                    Some(available),
                    n.saturating_mul(GIB),
                    "DevUnison advisory: free memory fluctuates; not a vendor requirement",
                    true,
                ));
            }
        }
    }
    if let Some(n) = p.recommended_ram_gib {
        c.push(threshold(
            "Recommended RAM",
            h.installed_memory.or(h.total_memory),
            n.saturating_mul(GIB),
            "Official recommendation",
            true,
        ))
    }
    if let Some(n) = p.disk_gib {
        c.push(threshold(
            "Free space on selected volume",
            volume
                .and_then(|v| h.volumes.iter().find(|d| d.id == v))
                .filter(|d| d.caller_verified)
                .map(|d| d.free_bytes),
            n.saturating_mul(GIB),
            &p.disk_basis,
            false,
        ))
    }
    if let Some(n) = p.recommended_disk_gib {
        c.push(threshold(
            "Recommended free space",
            volume
                .and_then(|v| h.volumes.iter().find(|d| d.id == v))
                .filter(|d| d.caller_verified)
                .map(|d| d.free_bytes),
            n.saturating_mul(GIB),
            "Official recommendation",
            true,
        ))
    }
    if extra_mib > 0 {
        let base = p.disk_gib.unwrap_or(0).saturating_mul(GIB);
        c.push(threshold(
            "Estimated total installation space",
            volume
                .and_then(|v| h.volumes.iter().find(|d| d.id == v))
                .filter(|d| d.caller_verified)
                .map(|d| d.free_bytes),
            base.saturating_add(extra_mib.saturating_mul(1048576)),
            "User estimate + profile minimum; extraction overhead not inferred",
            false,
        ))
    }
    let masked = |v: Option<bool>| {
        if h.hypervisor == Some(true) && v != Some(true) {
            None
        } else {
            v
        }
    };
    if p.virtualization {
        c.push(flag(
            "Hardware virtualization",
            masked(h.cpu.virtualization),
            "Enabled; active hypervisor can mask firmware flags",
        ))
    }
    if p.slat {
        c.push(flag(
            "Second-level address translation",
            masked(h.cpu.slat),
            "SLAT support",
        ))
    }
    if p.wsl2 {
        c.push(flag("Virtual Machine Platform", h.vm_platform, "Enabled"));
        // The legacy WSL optional feature is not required by every modern WSL2 installation.
        c.push(check(
            "WSL CLI version",
            match h
                .wsl_cli_version
                .as_deref()
                .and_then(|v| version_at_least(v, [2, 1, 5]))
            {
                Some(true) => Status::Compatible,
                Some(false) => Status::Limited,
                None => Status::Unknown,
            },
            h.wsl_cli_version.clone().unwrap_or("Unknown".into()),
            "2.1.5 or newer (Docker WSL backend; distro readiness separate)".into(),
            "Official minimum",
        ));
        c.push(check(
            "WSL kernel report",
            if h.wsl_kernel_version.is_some() {
                Status::Compatible
            } else {
                Status::Unknown
            },
            h.wsl_kernel_version.clone().unwrap_or("Unknown".into()),
            "Kernel version reported by WSL CLI; running distro not tested".into(),
            "Read-only CLI evidence",
        ));
        c.push(check(
            "Windows edition / servicing",
            if h.workstation == Some(false) {
                Status::Incompatible
            } else {
                Status::Unknown
            },
            h.os_name.clone().unwrap_or("Unknown".into()),
            "Supported desktop edition and servicing lifecycle".into(),
            "Official; lifecycle not automatically verified",
        ))
    }
    if let Some(n) = p.gpu_gib {
        let relevant: Vec<_> = h
            .gpus
            .iter()
            .filter(|g| !p.nvidia || g.vendor == Some(0x10de))
            .collect();
        let max = relevant.iter().filter_map(|g| g.dedicated_bytes).max();
        let required = if p.nvidia {
            n.saturating_mul(GIB)
        } else {
            n.saturating_mul(1_000_000_000)
        };
        let value = if (relevant.iter().any(|g| g.dedicated_bytes.is_none())
            || (p.nvidia && h.gpus.iter().any(|g| g.vendor.is_none())))
            && max.unwrap_or(0) < required
        {
            None
        } else {
            max
        };
        let mut gpu = threshold(
            "Dedicated VRAM (single GPU)",
            value,
            if p.nvidia {
                n.saturating_mul(GIB)
            } else {
                n.saturating_mul(1_000_000_000)
            },
            if p.nvidia {
                "User workload budget; not a vendor minimum"
            } else if p.id == "unreal-5" {
                "Official recommendation (capacity only)"
            } else {
                "Official minimum (capacity only)"
            },
            p.nvidia || p.id == "unreal-5",
        );
        if value.is_none()
            && relevant.is_empty()
            && h.gpu_enumerated
            && p.nvidia
            && h.gpus.iter().all(|g| g.vendor.is_some())
        {
            gpu.status = Status::Incompatible;
            gpu.actual = "No NVIDIA hardware adapter reported".into()
        }
        c.push(gpu)
    }
    if p.nvidia {
        let capability = h
            .gpus
            .iter()
            .filter(|g| g.vendor == Some(0x10de))
            .filter_map(|g| g.cuda_driver_max.as_deref())
            .collect::<Vec<_>>();
        c.push(check(
            "CUDA driver capability",
            Status::Unknown,
            if capability.is_empty() {
                "Unknown".into()
            } else {
                capability.join(", ")
            },
            "Verify selected model/framework build, GPU architecture, toolkit and driver".into(),
            "Vendor compatibility is version-specific",
        ))
    }
    for m in &p.manual {
        c.push(check(
            m,
            Status::Unknown,
            "Not verified".into(),
            "Manual or later dependency validation".into(),
            "Profile limitation",
        ))
    }
    let status = if c.iter().any(|x| x.status == Status::Incompatible) {
        Status::Incompatible
    } else if c.iter().any(|x| x.status == Status::Limited) {
        Status::Limited
    } else if c.iter().any(|x| x.status == Status::Unknown) {
        Status::Unknown
    } else {
        Status::Compatible
    };
    Assessment {
        id: p.id.clone(),
        status,
        checks: c,
        alternative: p.alternative.clone(),
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct AssetAssessment {
    pub os: String,
    pub arch: String,
    pub size: Option<u64>,
    pub platform: Status,
    pub download_space: Status,
}
/// Match an individual release asset, not the complete tool's installation requirements.
pub fn assess_asset(
    h: &Hardware,
    os: &str,
    arch: &str,
    size: Option<u64>,
    volume: Option<&str>,
) -> AssetAssessment {
    let known_os = matches!(os, "windows" | "macos" | "linux" | "any");
    let known_arch = matches!(arch, "x64" | "arm64" | "x86" | "any");
    let os_match = os == "any" || os == h.os;
    let arch_match = arch == "any" || h.cpu.architecture.as_deref() == Some(arch);
    let platform = if known_os
        && os != "any"
        && matches!(h.os.as_str(), "windows" | "macos" | "linux")
        && !os_match
        || known_arch && arch != "any" && h.cpu.architecture.is_some() && !arch_match
    {
        Status::Incompatible
    } else if !known_os || !known_arch || !os_match || !arch_match {
        Status::Unknown
    } else {
        Status::Compatible
    };
    let available = volume
        .and_then(|v| h.volumes.iter().find(|d| d.id == v && d.caller_verified))
        .map(|d| d.free_bytes);
    let download_space = match (available, size) {
        (Some(a), Some(s)) if s > 0 && a >= s => Status::Compatible,
        (Some(_), Some(s)) if s > 0 => Status::Incompatible,
        _ => Status::Unknown,
    };
    AssetAssessment {
        os: os.into(),
        arch: arch.into(),
        size,
        platform,
        download_space,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn p(id: &str) -> Profile {
        profiles()
            .unwrap()
            .into_iter()
            .find(|p| p.id == id)
            .unwrap()
    }
    fn host() -> Hardware {
        Hardware {
            os: "windows".into(),
            os_build: Some(22631),
            cpu: Cpu {
                architecture: Some("x64".into()),
                virtualization: Some(true),
                slat: Some(true),
                ..Default::default()
            },
            installed_memory: Some(32 * GIB),
            total_memory: Some(32 * GIB),
            volumes: vec![Volume {
                id: "E:".into(),
                total_bytes: 200 * GIB,
                free_bytes: 100 * GIB,
                caller_verified: true,
            }],
            ..Default::default()
        }
    }
    #[test]
    fn unique_profiles() {
        let ps = profiles().unwrap();
        assert!(ps.len() >= 8);
        let ids: std::collections::HashSet<_> = ps.iter().map(|p| &p.id).collect();
        assert_eq!(ids.len(), ps.len());
        assert!(ps
            .iter()
            .all(|p| p.source.starts_with("https://") && !p.reviewed.is_empty()));
    }
    #[test]
    fn native_ios_on_windows_is_incompatible() {
        assert_eq!(
            assess(&host(), &p("xcode"), Some("E:"), 0).status,
            Status::Incompatible
        )
    }
    #[test]
    fn android_low_ram_is_incompatible() {
        let mut h = host();
        h.installed_memory = Some(4 * GIB);
        h.total_memory = Some(4 * GIB);
        assert_eq!(
            assess(&h, &p("android-studio"), Some("E:"), 0).status,
            Status::Incompatible
        )
    }
    #[test]
    fn low_disk_uses_selected_volume() {
        let mut h = host();
        h.volumes.push(Volume {
            id: "D:".into(),
            total_bytes: GIB,
            free_bytes: GIB,
            caller_verified: true,
        });
        assert_eq!(
            assess(&h, &p("android-studio"), Some("D:"), 0).status,
            Status::Incompatible
        )
    }
    #[test]
    fn unknown_not_pass() {
        let h = Hardware {
            os: "windows".into(),
            ..Default::default()
        };
        assert_eq!(
            assess(&h, &p("android-studio"), None, 0).status,
            Status::Unknown
        )
    }
    #[test]
    fn hypervisor_masks_negative_flags() {
        let mut h = host();
        h.hypervisor = Some(true);
        h.cpu.virtualization = Some(false);
        h.cpu.slat = Some(false);
        let r = assess(&h, &p("docker-wsl"), Some("E:"), 0);
        assert_eq!(
            r.checks
                .iter()
                .find(|x| x.label == "Hardware virtualization")
                .unwrap()
                .status,
            Status::Unknown
        )
    }
    #[test]
    fn no_gpu_memory_summing() {
        let mut h = host();
        h.gpu_enumerated = true;
        h.gpus = vec![
            Gpu {
                vendor: Some(0x10de),
                dedicated_bytes: Some(6 * GIB),
                ..Default::default()
            };
            2
        ];
        let r = assess(&h, &p("ai-12gb"), Some("E:"), 0);
        assert_eq!(
            r.checks
                .iter()
                .find(|x| x.label.starts_with("Dedicated"))
                .unwrap()
                .status,
            Status::Limited
        )
    }
    #[test]
    fn storage_estimate_adds_without_overflow() {
        let h = host();
        let r = assess(&h, &p("android-studio"), Some("E:"), u64::MAX);
        assert_eq!(r.status, Status::Incompatible)
    }
    #[test]
    fn wsl_version_numeric() {
        assert_eq!(version_at_least("2.10.0.0", [2, 1, 5]), Some(true));
        assert_eq!(version_at_least("2.1.4", [2, 1, 5]), Some(false));
        assert_eq!(version_at_least("unknown", [2, 1, 5]), None)
    }
    #[test]
    fn platform_only_pass_never_claims_full_install() {
        let h = host();
        let r = assess(&h, &p("flutter-windows"), Some("E:"), 0);
        assert_eq!(r.status, Status::Unknown)
    }
    #[test]
    fn all_statuses_and_architecture_boundaries() {
        let mut h = host();
        assert_eq!(assess(&h, &p("wsl-os"), None, 0).status, Status::Compatible);
        h.os_build = Some(19040);
        assert_eq!(
            assess(&h, &p("wsl-os"), None, 0).status,
            Status::Incompatible
        );
        h.os_build = Some(22631);
        h.cpu.architecture = Some("x86".into());
        assert_eq!(
            assess(&h, &p("wsl-os"), None, 0).status,
            Status::Incompatible
        );
        h.cpu.architecture = None;
        assert_eq!(assess(&h, &p("wsl-os"), None, 0).status, Status::Unknown);
    }
    #[test]
    fn unverified_quota_is_unknown_not_pass() {
        let mut h = host();
        h.volumes[0].caller_verified = false;
        let r = assess(&h, &p("android-studio"), Some("E:"), 0);
        assert_eq!(
            r.checks
                .iter()
                .find(|c| c.label == "Free space on selected volume")
                .unwrap()
                .status,
            Status::Unknown
        );
    }
    #[test]
    fn reserved_memory_does_not_fail_installed_ram_gate() {
        let mut h = host();
        h.installed_memory = Some(8 * GIB);
        h.total_memory = Some(8 * GIB - 128 * 1024 * 1024);
        let r = assess(&h, &p("android-studio"), Some("E:"), 0);
        assert_eq!(
            r.checks
                .iter()
                .find(|c| c.label == "Installed RAM")
                .unwrap()
                .status,
            Status::Compatible
        );
    }
    #[test]
    fn android_decimal_vram_and_unreal_recommendation() {
        let mut h = host();
        h.gpus = vec![Gpu {
            dedicated_bytes: Some(4_198_498_304),
            vendor: Some(0x10de),
            ..Default::default()
        }];
        h.gpu_enumerated = true;
        let r = assess(&h, &p("android-emulator"), Some("E:"), 0);
        assert_eq!(
            r.checks
                .iter()
                .find(|c| c.label.starts_with("Dedicated"))
                .unwrap()
                .status,
            Status::Compatible
        );
        let r = assess(&h, &p("unreal-5"), Some("E:"), 0);
        assert_eq!(
            r.checks
                .iter()
                .find(|c| c.label.starts_with("Dedicated"))
                .unwrap()
                .status,
            Status::Limited
        );
    }
    #[test]
    fn docker_windows_11_build_floor() {
        let mut h = host();
        h.os_build = Some(22000);
        assert_eq!(
            assess(&h, &p("docker-wsl"), Some("E:"), 0).status,
            Status::Incompatible
        );
    }
    #[test]
    fn unknown_vendor_and_no_gpu_are_distinct() {
        let mut h = host();
        h.gpu_enumerated = true;
        h.gpus = vec![Gpu {
            name: "Unidentified adapter".into(),
            ..Default::default()
        }];
        let r = assess(&h, &p("ai-8gb"), None, 0);
        assert_eq!(
            r.checks
                .iter()
                .find(|c| c.label.starts_with("Dedicated"))
                .unwrap()
                .status,
            Status::Unknown
        );
        h.gpus.clear();
        assert_eq!(
            assess(&h, &p("ai-8gb"), None, 0).status,
            Status::Incompatible
        );
    }
    #[test]
    fn release_asset_match_does_not_assume_emulation_or_missing_sizes() {
        let mut h = host();
        let a = assess_asset(&h, "windows", "x64", Some(GIB), Some("E:"));
        assert_eq!(a.platform, Status::Compatible);
        assert_eq!(a.download_space, Status::Compatible);
        let a = assess_asset(&h, "windows", "arm64", Some(GIB), Some("E:"));
        assert_eq!(a.platform, Status::Incompatible);
        let a = assess_asset(&h, "windows", "unknown", None, Some("E:"));
        assert_eq!(a.platform, Status::Unknown);
        assert_eq!(a.download_space, Status::Unknown);
        h.volumes[0].free_bytes = 1;
        assert_eq!(
            assess_asset(&h, "windows", "x64", Some(GIB), Some("E:")).download_space,
            Status::Incompatible
        );
        h.volumes[0].caller_verified = false;
        assert_eq!(
            assess_asset(&h, "windows", "x64", Some(GIB), Some("E:")).download_space,
            Status::Unknown
        );
    }
    #[test]
    fn wsl_cli_not_store_proxy_and_legacy_feature_not_required() {
        let mut h = host();
        h.wsl_version = Some("3.0.0".into());
        h.wsl_feature = Some(false);
        let r = assess(&h, &p("docker-wsl"), None, 0);
        assert_eq!(
            r.checks
                .iter()
                .find(|c| c.label == "WSL CLI version")
                .unwrap()
                .status,
            Status::Unknown
        );
        h.wsl_cli_version = Some("2.1.5".into());
        let r = assess(&h, &p("docker-wsl"), None, 0);
        assert_eq!(
            r.checks
                .iter()
                .find(|c| c.label == "WSL CLI version")
                .unwrap()
                .status,
            Status::Compatible
        );
        assert!(!r.checks.iter().any(|c| c.label == "WSL optional feature"));
    }
    #[test]
    fn unscoped_platform_and_foreign_linux_asset() {
        let h = host();
        let mut profile = p("wsl-os");
        profile.windows_only = false;
        profile.macos_only = false;
        assert_eq!(
            assess(&h, &profile, None, 0).checks[0].status,
            Status::Unknown
        );
        assert_eq!(
            assess_asset(&h, "linux", "x64", None, None).platform,
            Status::Incompatible
        );
    }
}
