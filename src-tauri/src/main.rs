#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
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
    catalog_locks: std::sync::Arc<[Mutex<()>; 9]>,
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
        && result.invalid_provider_denied;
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
fn main() {
    let smoke = cfg!(debug_assertions) && std::env::args_os().any(|a| a == "--smoke-test");
    tauri::Builder::default()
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
            app.manage(AppState {
                store: Mutex::new(store),
                platform: Box::new(Host),
                data_dir,
                smoke,
                catalog_locks: std::sync::Arc::new(std::array::from_fn(|_| Mutex::new(()))),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            dashboard,
            set_theme,
            restricted_probe,
            report_smoke,
            catalog_list,
            catalog_versions
        ])
        .run(tauri::generate_context!())
        .expect("DevUnison desktop initialization failed");
}
