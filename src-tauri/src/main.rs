#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod dependency_ipc;
use devunison_core::{Dashboard, PlatformAdapter, Theme};
use devunison_platform::Host;
use devunison_storage::{StorageError, Store};
use serde::Serialize;
use std::{path::PathBuf, sync::Mutex};
use tauri::{Manager, State};

struct AppState {
    store: Mutex<Store>,
    platform: Box<dyn PlatformAdapter>,
    data_dir: PathBuf,
    smoke: bool,
    dependencies: std::sync::Arc<Mutex<dependency_ipc::DependencyState>>,
    catalog_locks: std::sync::Arc<[Mutex<()>; devunison_catalog::Provider::ALL.len()]>,
    hardware_cache: std::sync::Arc<
        Mutex<Option<(std::time::Instant, devunison_core::compatibility::Hardware)>>,
    >,
}
#[derive(Debug, Serialize)]
struct ApiError {
    code: &'static str,
    message: &'static str,
}
fn storage_error(err: StorageError) -> ApiError {
    match err {
        StorageError::NewerSchema => ApiError {
            code: "newer_schema",
            message: "Local data requires a newer DevUnison version.",
        },
        _ => ApiError {
            code: "storage_error",
            message: "Local data could not be accessed. Restart or check storage availability.",
        },
    }
}
fn lock_error() -> ApiError {
    ApiError {
        code: "state_unavailable",
        message: "Application state is unavailable. Restart DevUnison.",
    }
}
#[derive(Serialize)]
struct Bootstrap {
    #[serde(flatten)]
    dashboard: Dashboard,
    smoke_test: bool,
}
fn snapshot(state: &AppState) -> Result<Bootstrap, ApiError> {
    let store = state.store.lock().map_err(|_| lock_error())?;
    Ok(Bootstrap {
        dashboard: Dashboard {
            version: env!("CARGO_PKG_VERSION").into(),
            schema_version: store.schema_version().map_err(storage_error)?,
            platform: state.platform.facts(),
            theme: store.theme().map_err(storage_error)?,
            events: store.recent_events().map_err(storage_error)?,
        },
        smoke_test: state.smoke,
    })
}
#[tauri::command]
fn dashboard(state: State<'_, AppState>) -> Result<Bootstrap, ApiError> {
    snapshot(&state)
}
#[tauri::command]
fn set_theme(theme: Theme, state: State<'_, AppState>) -> Result<Bootstrap, ApiError> {
    state
        .store
        .lock()
        .map_err(|_| lock_error())?
        .set_theme(theme)
        .map_err(storage_error)?;
    snapshot(&state)
}
// This harmless sentinel is intentionally NOT granted to any window.
#[tauri::command]
fn restricted_probe() -> &'static str {
    "unexpected permission"
}
#[derive(serde::Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct SmokeResult {
    rendered: bool,
    theme_persisted: bool,
    invalid_theme_rejected: bool,
    restricted_denied: bool,
    unknown_denied: bool,
    catalog_loaded: bool,
    catalog_rendered: bool,
    catalog_offline: bool,
    invalid_provider_denied: bool,
    supplemental_catalog_loaded: bool,
    invalid_observation_denied: bool,
    hardware_loaded: bool,
    compatibility_rendered: bool,
    invalid_profile_denied: bool,
    invalid_volume_denied: bool,
    oversized_estimate_denied: bool,
    release_empty_cache: bool,
    dependency_fixture_loaded: bool,
    dependency_rendered: bool,
    setup_rendered: bool,
    invalid_dependency_page_denied: bool,
    invalid_target_denied: bool,
    invalid_probe_denied: bool,
    invalid_resolver_denied: bool,
    installed_evidence_loaded: bool,
    lock_metadata_loaded: bool,
    invalid_native_adapters_denied: bool,
}
#[tauri::command]
fn report_smoke(
    result: SmokeResult,
    state: State<'_, AppState>,
    app: tauri::AppHandle,
) -> Result<(), ApiError> {
    if !state.smoke {
        return Err(ApiError {
            code: "disabled",
            message: "Smoke mode is disabled.",
        });
    }
    let pass = result.rendered
        && result.theme_persisted
        && result.invalid_theme_rejected
        && result.restricted_denied
        && result.unknown_denied
        && result.catalog_loaded
        && result.catalog_rendered
        && result.catalog_offline
        && result.invalid_provider_denied
        && result.supplemental_catalog_loaded
        && result.invalid_observation_denied
        && result.hardware_loaded
        && result.compatibility_rendered
        && result.invalid_profile_denied
        && result.invalid_volume_denied
        && result.oversized_estimate_denied
        && result.release_empty_cache
        && result.dependency_fixture_loaded
        && result.dependency_rendered
        && result.setup_rendered
        && result.invalid_dependency_page_denied
        && result.invalid_target_denied
        && result.invalid_probe_denied
        && result.invalid_resolver_denied
        && result.installed_evidence_loaded
        && result.lock_metadata_loaded
        && result.invalid_native_adapters_denied;
    let snap = snapshot(&state)?;
    let report = serde_json::json!({"passed":pass,"checks":result,"schema_version":snap.dashboard.schema_version,"theme":snap.dashboard.theme,"platform":snap.dashboard.platform.os});
    let json = serde_json::to_vec_pretty(&report).map_err(|_| lock_error())?;
    std::fs::write(state.data_dir.join("smoke-result.json"), json).map_err(|_| ApiError {
        code: "smoke_write_failed",
        message: "Unable to save smoke report.",
    })?;
    app.exit(if pass { 0 } else { 1 });
    Ok(())
}
fn catalog_error(_: devunison_catalog::Error) -> ApiError {
    ApiError {
        code: "catalog_error",
        message: "Catalog data could not be loaded. Retry or check local storage.",
    }
}
#[tauri::command]
fn catalog_list() -> Result<devunison_catalog::Catalog, ApiError> {
    devunison_catalog::catalog().map_err(catalog_error)
}
#[tauri::command]
async fn catalog_versions(
    provider: devunison_catalog::Provider,
    refresh: bool,
    offline: bool,
    state: State<'_, AppState>,
) -> Result<devunison_catalog::View, ApiError> {
    let path = state.data_dir.join("catalog-cache.sqlite3");
    let locks = state.catalog_locks.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let i = devunison_catalog::Provider::ALL
            .iter()
            .position(|p| *p == provider)
            .ok_or_else(lock_error)?;
        let _lock = locks[i].lock().map_err(|_| lock_error())?;
        let mut cache = devunison_catalog::Cache::open(&path).map_err(catalog_error)?;
        let t = devunison_catalog::now();
        if offline {
            return cache.read(provider, t).map_err(catalog_error);
        }
        let http = devunison_catalog::Http::with_cache(&path).map_err(catalog_error)?;
        cache
            .refresh(provider, t, refresh, &http)
            .map_err(catalog_error)
    })
    .await
    .map_err(|_| lock_error())?
}

#[tauri::command]
async fn catalog_asset_size(
    provider: devunison_catalog::Provider,
    url: String,
    state: State<'_, AppState>,
) -> Result<Option<u64>, ApiError> {
    if url.len() > 2048 {
        return Err(catalog_error(devunison_catalog::Error::Invalid));
    }
    let path = state.data_dir.join("catalog-cache.sqlite3");
    let locks = state.catalog_locks.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let i = devunison_catalog::Provider::ALL
            .iter()
            .position(|p| *p == provider)
            .ok_or_else(lock_error)?;
        let _lock = locks[i].lock().map_err(|_| lock_error())?;
        let cache = devunison_catalog::Cache::open(&path).map_err(catalog_error)?;
        let view = cache
            .read(provider, devunison_catalog::now())
            .map_err(catalog_error)?;
        let asset = view
            .snapshot
            .and_then(|s| {
                s.releases
                    .into_iter()
                    .flat_map(|r| r.assets)
                    .find(|a| a.url == url)
            })
            .ok_or_else(|| catalog_error(devunison_catalog::Error::Invalid))?;
        devunison_catalog::Http::new()
            .and_then(|h| h.asset_size(provider, &asset))
            .map_err(catalog_error)
    })
    .await
    .map_err(|_| lock_error())?
}

#[derive(Serialize)]
struct HardwareView {
    hardware: devunison_core::compatibility::Hardware,
    profiles: Vec<devunison_core::compatibility::Profile>,
}
fn requirement_profiles() -> Result<Vec<devunison_core::compatibility::Profile>, ApiError> {
    use devunison_core::compatibility::Profile;
    let mut profiles = devunison_core::compatibility::profiles().map_err(|_| compat_error())?;
    let catalog = devunison_catalog::catalog().map_err(|_| compat_error())?;
    for e in catalog.entries {
        profiles.push(Profile {
            id: format!("catalog:{}", e.id),
            name: format!("{} — unverified requirements", e.name),
            source: e.docs.unwrap_or_default(),
            reviewed: "Not reviewed for this exact tool".into(),
            scope: "Catalog entry only; version-specific requirement profile not yet verified."
                .into(),
            windows_only: false,
            macos_only: false,
            x64_only: false,
            min_build: None,
            ram_gib: None,
            recommended_ram_gib: None,
            disk_gib: None,
            recommended_disk_gib: None,
            disk_basis: "Not verified".into(),
            virtualization: false,
            slat: false,
            wsl2: false,
            gpu_gib: None,
            nvidia: false,
            manual: vec!["Exact version, supported platforms and hardware requirements".into()],
            alternative:
                "Consult official requirements and select a reviewed profile if available.".into(),
        });
    }
    Ok(profiles)
}
fn compat_error() -> ApiError {
    ApiError {
        code: "compatibility_unavailable",
        message: "System compatibility information unavailable. Rescan the system.",
    }
}
#[tauri::command]
async fn hardware_scan(
    refresh: bool,
    state: State<'_, AppState>,
) -> Result<HardwareView, ApiError> {
    let cache = state.hardware_cache.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut guard = cache.lock().map_err(|_| lock_error())?;
        let use_cache = guard.as_ref().is_some_and(|(t, _)| {
            t.elapsed() < std::time::Duration::from_secs(if refresh { 5 } else { 30 })
        });
        if !use_cache {
            *guard = Some((
                std::time::Instant::now(),
                devunison_platform::hardware::scan(),
            ));
        }
        let hardware = guard.as_ref().ok_or_else(compat_error)?.1.clone();
        Ok(HardwareView {
            hardware,
            profiles: requirement_profiles()?,
        })
    })
    .await
    .map_err(|_| lock_error())?
}
#[tauri::command]
async fn compatibility_assess(
    profile_id: String,
    volume: Option<String>,
    extra_mib: u64,
    state: State<'_, AppState>,
) -> Result<devunison_core::compatibility::Assessment, ApiError> {
    let cache = state.hardware_cache.clone();
    tauri::async_runtime::spawn_blocking(move || {
        if profile_id.len() > 100 || extra_mib > 1048576 {
            return Err(compat_error());
        }
        let p = requirement_profiles()?
            .into_iter()
            .find(|p| p.id == profile_id)
            .ok_or_else(compat_error)?;
        let guard = cache.lock().map_err(|_| lock_error())?;
        let h = &guard.as_ref().ok_or_else(compat_error)?.1;
        if volume
            .as_ref()
            .is_some_and(|v| !h.volumes.iter().any(|d| &d.id == v))
        {
            return Err(compat_error());
        }
        Ok(devunison_core::compatibility::assess(
            h,
            &p,
            volume.as_deref(),
            extra_mib,
        ))
    })
    .await
    .map_err(|_| lock_error())?
}

#[derive(Serialize)]
struct ReleaseAssetView {
    cache_status: String,
    fetched_at: Option<u64>,
    release_found: bool,
    assets: Vec<devunison_core::compatibility::AssetAssessment>,
}
#[tauri::command]
async fn release_asset_check(
    provider: devunison_catalog::Provider,
    version: String,
    channel: devunison_catalog::Channel,
    volume: Option<String>,
    state: State<'_, AppState>,
) -> Result<ReleaseAssetView, ApiError> {
    let path = state.data_dir.join("catalog-cache.sqlite3");
    let hardware = state.hardware_cache.clone();
    tauri::async_runtime::spawn_blocking(move || {
        if version.len() > 100 || version.is_empty() {
            return Err(compat_error());
        }
        let guard = hardware.lock().map_err(|_| lock_error())?;
        let h = &guard.as_ref().ok_or_else(compat_error)?.1;
        if volume
            .as_ref()
            .is_some_and(|v| !h.volumes.iter().any(|d| &d.id == v))
        {
            return Err(compat_error());
        }
        let c = devunison_catalog::Cache::open(&path).map_err(catalog_error)?;
        let v = c
            .read(provider, devunison_catalog::now())
            .map_err(catalog_error)?;
        let fetched_at = v.snapshot.as_ref().map(|s| s.fetched_at);
        let release = v.snapshot.as_ref().and_then(|s| {
            s.releases
                .iter()
                .find(|r| r.version == version && r.channel == channel)
        });
        let assets = release
            .map(|r| {
                r.assets
                    .iter()
                    .map(|a| {
                        devunison_core::compatibility::assess_asset(
                            h,
                            &a.os,
                            &a.arch,
                            a.size,
                            volume.as_deref(),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        Ok(ReleaseAssetView {
            cache_status: v.status,
            fetched_at,
            release_found: release.is_some(),
            assets,
        })
    })
    .await
    .map_err(|_| lock_error())?
}

#[tauri::command]
async fn catalog_observations(
    state: State<'_, AppState>,
) -> Result<devunison_catalog::observations::ObservationSet, ApiError> {
    let path = state.data_dir.join("catalog-cache.sqlite3");
    tauri::async_runtime::spawn_blocking(move || {
        devunison_catalog::observations::Daily::open(&path)
            .and_then(|d| d.observations(&path, devunison_catalog::now()))
            .map_err(catalog_error)
    })
    .await
    .map_err(|_| lock_error())?
}
#[tauri::command]
async fn catalog_set_daily(
    enabled: bool,
    state: State<'_, AppState>,
) -> Result<devunison_catalog::observations::DailyStatus, ApiError> {
    let path = state.data_dir.join("catalog-cache.sqlite3");
    tauri::async_runtime::spawn_blocking(move || {
        let d = devunison_catalog::observations::Daily::open(&path).map_err(catalog_error)?;
        d.set_enabled(enabled).map_err(catalog_error)?;
        d.status(devunison_catalog::now()).map_err(catalog_error)
    })
    .await
    .map_err(|_| lock_error())?
}

#[tauri::command]
async fn catalog_refresh_observation(
    entry: String,
    state: State<'_, AppState>,
) -> Result<devunison_catalog::observations::ObservationSet, ApiError> {
    if entry.len() > 64 {
        return Err(catalog_error(devunison_catalog::Error::Invalid));
    }
    let path = state.data_dir.join("catalog-cache.sqlite3");
    let locks = state.catalog_locks.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let d = devunison_catalog::observations::Daily::open(&path).map_err(catalog_error)?;
        if let Some(p) = d.related_provider(&entry).map_err(catalog_error)? {
            let i = devunison_catalog::Provider::ALL
                .iter()
                .position(|v| *v == p)
                .ok_or_else(lock_error)?;
            let _guard = locks[i].lock().map_err(|_| lock_error())?;
            let mut c = devunison_catalog::Cache::open(&path).map_err(catalog_error)?;
            let h = devunison_catalog::Http::with_cache(&path).map_err(catalog_error)?;
            c.refresh(p, devunison_catalog::now(), false, &h)
                .map_err(catalog_error)?;
        } else {
            d.refresh_entry(&entry).map_err(catalog_error)?;
        }
        d.observations(&path, devunison_catalog::now())
            .map_err(catalog_error)
    })
    .await
    .map_err(|_| lock_error())?
}
fn start_catalog_daily(
    path: PathBuf,
    locks: std::sync::Arc<[Mutex<()>; devunison_catalog::Provider::ALL.len()]>,
) {
    // Process-local worker. No scheduled task, Windows startup change, or privilege elevation.
    std::thread::spawn(move || loop {
        if let Ok(daily) = devunison_catalog::observations::Daily::open(&path) {
            if daily.enabled().unwrap_or(false) {
                let _ = daily.refresh_supplemental(true);
                for (index, p) in devunison_catalog::Provider::ALL.iter().copied().enumerate() {
                    if !daily.enabled().unwrap_or(false) {
                        break;
                    }
                    let Ok(_guard) = locks[index].try_lock() else {
                        continue;
                    };
                    let t = devunison_catalog::now();
                    if !daily.claim_provider(p, t).unwrap_or(false) {
                        continue;
                    }
                    if let (Ok(mut c), Ok(h)) = (
                        devunison_catalog::Cache::open(&path),
                        devunison_catalog::Http::with_cache(&path),
                    ) {
                        let _ = c.refresh(p, t, false, &h);
                    }
                }
            }
        }
        std::thread::sleep(std::time::Duration::from_secs(60));
    });
}

fn main() {
    let smoke = cfg!(debug_assertions) && std::env::args_os().any(|a| a == "--smoke-test");
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(move |app| {
            // Dev/test environment override is local process configuration, never exposed via IPC.
            let data_dir = if cfg!(debug_assertions) {
                match std::env::var_os("DEVUNISON_DATA_DIR") {
                    Some(path) => {
                        let p = PathBuf::from(path);
                        if !p.is_absolute() {
                            return Err("DEVUNISON_DATA_DIR must be absolute".into());
                        }
                        p
                    }
                    None => app.path().app_local_data_dir()?,
                }
            } else {
                app.path().app_local_data_dir()?
            };
            std::fs::create_dir_all(&data_dir)?;
            let store = Store::open(&data_dir.join("devunison.sqlite3"))?;
            store.record_start()?;
            let catalog_locks = std::sync::Arc::new(std::array::from_fn(|_| Mutex::new(())));
            if !smoke {
                start_catalog_daily(
                    data_dir.join("catalog-cache.sqlite3"),
                    catalog_locks.clone(),
                );
            }
            app.manage(AppState {
                store: Mutex::new(store),
                platform: Box::new(Host),
                data_dir,
                smoke,
                dependencies: std::sync::Arc::new(Mutex::new(
                    dependency_ipc::DependencyState::default(),
                )),
                catalog_locks,
                hardware_cache: std::sync::Arc::new(Mutex::new(None)),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            dashboard,
            set_theme,
            restricted_probe,
            report_smoke,
            catalog_list,
            catalog_versions,
            catalog_asset_size,
            catalog_observations,
            catalog_set_daily,
            catalog_refresh_observation,
            hardware_scan,
            compatibility_assess,
            release_asset_check,
            dependency_ipc::dependency_state,
            dependency_ipc::dependency_scan_host,
            dependency_ipc::dependency_open_project,
            dependency_ipc::dependency_rescan_project,
            dependency_ipc::dependency_clear_project,
            dependency_ipc::dependency_page,
            dependency_ipc::dependency_targets,
            dependency_ipc::dependency_preset,
            dependency_ipc::dependency_probe_candidate,
            dependency_ipc::dependency_resolve_npm,
            dependency_ipc::dependency_validate_composer,
            dependency_ipc::dependency_validate_python,
            dependency_ipc::dependency_validate_pnpm,
            dependency_ipc::dependency_validate_yarn,
            dependency_ipc::dependency_validate_go,
            dependency_ipc::dependency_validate_bun,
            dependency_ipc::dependency_smoke_fixture
        ])
        .run(tauri::generate_context!())
        .expect("DevUnison desktop initialization failed");
}
