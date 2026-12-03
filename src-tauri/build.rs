fn main() {
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "dashboard",
            "set_theme",
            "restricted_probe",
            "report_smoke",
            "catalog_list",
            "catalog_versions",
            "hardware_scan",
            "compatibility_assess",
            "release_asset_check",
        ]),
    ))
    .expect("Tauri build configuration");
}
