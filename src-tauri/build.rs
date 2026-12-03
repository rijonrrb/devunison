fn main() {
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "dashboard",
            "set_theme",
            "restricted_probe",
            "report_smoke",
            "catalog_list",
            "catalog_versions",
            "catalog_asset_size",
            "hardware_scan",
            "compatibility_assess",
            "release_asset_check",
            "dependency_state",
            "dependency_scan_host",
            "dependency_open_project",
            "dependency_rescan_project",
            "dependency_clear_project",
            "dependency_page",
            "dependency_targets",
            "dependency_preset",
            "dependency_smoke_fixture",
            "dependency_probe_candidate",
            "dependency_resolve_npm",
        ]),
    ))
    .expect("Tauri build configuration");
}
