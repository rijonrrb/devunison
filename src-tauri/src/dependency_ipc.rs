use super::{lock_error, ApiError, AppState};
use devunison_dependencies as deps;
use serde::{Deserialize, Serialize};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

#[derive(Default)]
pub(crate) struct DependencyState {
    inventory: Option<(Instant, deps::Inventory)>,
    project: Option<deps::Analysis>,
    plan: Option<deps::Plan>,
    resolution: Option<deps::ResolutionEvidence>,
    generation: u64,
}
#[derive(Serialize)]
pub(crate) struct Summary {
    generation: u64,
    root: Option<String>,
    root_files: Vec<String>,
    frameworks: Vec<String>,
    inventory_ready: bool,
    native_architecture: Option<String>,
    service_scan_complete: bool,
    service_candidates: usize,
    inventory_ms: Option<u64>,
    analysis_ms: Option<u64>,
    candidates: usize,
    probes: Vec<deps::ProbeEvidence>,
    resolution: Option<deps::ResolutionEvidence>,
    files: usize,
    installed: usize,
    lock_installed: usize,
    lock_installed_partial: bool,
    requirements: usize,
    locked: usize,
    edges: usize,
    issues: usize,
    checks: usize,
    steps: usize,
    instructions: Vec<deps::ProjectInstruction>,
    truncated: bool,
    executable: bool,
}
fn error() -> ApiError {
    ApiError{code:"dependency_unavailable",message:"Dependency analysis unavailable. Select an existing local project folder or retry. No project commands were executed."}
}
impl DependencyState {
    fn summary(&self) -> Summary {
        let a = self.project.as_ref();
        let i = self.inventory.as_ref().map(|(_, x)| x);
        let p = self.plan.as_ref();
        Summary {
            generation: self.generation,
            root: a.map(|x| x.root.clone()),
            root_files: a
                .map(|x| {
                    x.files
                        .iter()
                        .filter(|f| !f.path.contains('/') && f.status == "parsed")
                        .map(|f| f.path.clone())
                        .collect()
                })
                .unwrap_or_default(),
            frameworks: a.map(|x| x.frameworks.clone()).unwrap_or_default(),
            inventory_ready: i.is_some(),
            native_architecture: i.and_then(|x| x.native_architecture.clone()),
            service_scan_complete: i.is_some_and(|x| x.service_scan_complete),
            service_candidates: i.map_or(0, |x| x.service_candidates),
            inventory_ms: i.map(|x| x.elapsed_ms),
            analysis_ms: a.map(|x| x.elapsed_ms),
            candidates: i.map_or(0, |x| x.candidates.len()),
            probes: i.map(|x| x.probes.clone()).unwrap_or_default(),
            resolution: self.resolution.clone(),
            files: a.map_or(0, |x| x.files.len()),
            installed: a.map_or(0, |x| x.installed.len()),
            lock_installed: a.map_or(0, |x| x.lock_installed.len()),
            lock_installed_partial: a.is_some_and(|x| x.lock_installed_partial),
            requirements: a.map_or(0, |x| x.requirements.len()),
            locked: a.map_or(0, |x| x.locked.len()),
            edges: a.map_or(0, |x| x.edges.len()),
            issues: p.map_or(0, |x| x.issues.len()),
            checks: p.map_or(0, |x| x.checks.len()),
            steps: p.map_or(0, |x| x.steps.len()),
            instructions: p.map(|x| x.instructions.clone()).unwrap_or_default(),
            truncated: a.is_some_and(|x| x.truncated) || i.is_some_and(|x| x.truncated),
            executable: false,
        }
    }
    fn scan_inventory(&mut self, refresh: bool) {
        let stale = self
            .inventory
            .as_ref()
            .is_none_or(|(t, _)| t.elapsed() > Duration::from_secs(if refresh { 5 } else { 60 }));
        if stale {
            self.inventory = Some((Instant::now(), deps::discover()));
            self.resolution = None;
            self.replan();
            self.generation = self.generation.wrapping_add(1)
        }
    }
    fn replan(&mut self) {
        self.plan = self
            .project
            .as_ref()
            .zip(self.inventory.as_ref())
            .map(|(a, (_, i))| deps::plan(a, i));
    }
    fn scan(&mut self, root: PathBuf) -> Result<Summary, ApiError> {
        let a = deps::analyze(&root).map_err(|_| error())?;
        self.scan_inventory(false);
        self.project = Some(a);
        self.resolution = None;
        self.replan();
        self.generation = self.generation.wrapping_add(1);
        Ok(self.summary())
    }
}
#[tauri::command]
pub(crate) async fn dependency_state(state: State<'_, AppState>) -> Result<Summary, ApiError> {
    let d = state.dependencies.clone();
    tauri::async_runtime::spawn_blocking(move || Ok(d.lock().map_err(|_| lock_error())?.summary()))
        .await
        .map_err(|_| lock_error())?
}
#[tauri::command]
pub(crate) async fn dependency_scan_host(
    refresh: bool,
    state: State<'_, AppState>,
) -> Result<Summary, ApiError> {
    let d = state.dependencies.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut s = d.lock().map_err(|_| lock_error())?;
        s.scan_inventory(refresh);
        Ok(s.summary())
    })
    .await
    .map_err(|_| lock_error())?
}
#[tauri::command]
pub(crate) async fn dependency_open_project(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Summary, ApiError> {
    let d = state.dependencies.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut s = d.try_lock().map_err(|_| error())?;
        let Some(folder) = app
            .dialog()
            .file()
            .set_title("Select a local development project")
            .blocking_pick_folder()
        else {
            return Ok(s.summary());
        };
        s.scan(folder.into_path().map_err(|_| error())?)
    })
    .await
    .map_err(|_| lock_error())?
}
#[tauri::command]
pub(crate) async fn dependency_rescan_project(
    state: State<'_, AppState>,
) -> Result<Summary, ApiError> {
    let d = state.dependencies.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut s = d.lock().map_err(|_| lock_error())?;
        let root = s
            .project
            .as_ref()
            .map(|a| PathBuf::from(&a.root))
            .ok_or_else(error)?;
        s.scan(root)
    })
    .await
    .map_err(|_| lock_error())?
}
#[tauri::command]
pub(crate) async fn dependency_clear_project(
    state: State<'_, AppState>,
) -> Result<Summary, ApiError> {
    let d = state.dependencies.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut s = d.lock().map_err(|_| lock_error())?;
        s.project = None;
        s.resolution = None;
        s.plan = None;
        s.generation = s.generation.wrapping_add(1);
        Ok(s.summary())
    })
    .await
    .map_err(|_| lock_error())?
}
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Table {
    Candidates,
    Files,
    Requirements,
    Installed,
    LockInstalled,
    Locked,
    Edges,
    Issues,
    Checks,
    Steps,
}
#[derive(Serialize)]
pub(crate) struct Page {
    generation: u64,
    total: usize,
    rows: Vec<serde_json::Value>,
}
fn rows<T: Serialize>(
    data: &[T],
    offset: usize,
    limit: usize,
    needle: &str,
    text: impl Fn(&T) -> String,
    generation: u64,
) -> Result<Page, ApiError> {
    let mut page = Page {
        generation,
        total: 0,
        rows: Vec::new(),
    };
    for row in data {
        if !needle.is_empty() && !text(row).to_lowercase().contains(needle) {
            continue;
        }
        if page.total >= offset && page.rows.len() < limit {
            page.rows
                .push(serde_json::to_value(row).map_err(|_| error())?)
        }
        page.total += 1;
    }
    Ok(page)
}
#[tauri::command]
pub(crate) async fn dependency_page(
    table: Table,
    generation: u64,
    offset: usize,
    limit: usize,
    search: String,
    state: State<'_, AppState>,
) -> Result<Page, ApiError> {
    if limit == 0 || limit > 100 || offset > 100_000 || search.len() > 100 {
        return Err(error());
    }
    let d = state.dependencies.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let s = d.lock().map_err(|_| lock_error())?;
        if s.generation != generation {
            return Err(error());
        }
        let a = s.project.as_ref();
        let p = s.plan.as_ref();
        let i = s.inventory.as_ref().map(|(_, x)| x);
        let n = search.to_lowercase();
        match table {
            Table::Candidates => rows(
                i.map_or(&[][..], |x| &x.candidates),
                offset,
                limit,
                &n,
                |r| {
                    format!(
                        "{} {} {}",
                        r.tool,
                        r.version.as_deref().unwrap_or(""),
                        r.evidence
                    )
                },
                generation,
            ),
            Table::Files => rows(
                a.map_or(&[][..], |x| &x.files),
                offset,
                limit,
                &n,
                |r| format!("{} {}", r.path, r.status),
                generation,
            ),
            Table::Requirements => rows(
                a.map_or(&[][..], |x| &x.requirements),
                offset,
                limit,
                &n,
                |r| format!("{} {} {}", r.name, r.constraint, r.module),
                generation,
            ),
            Table::Installed => rows(
                a.map_or(&[][..], |x| &x.installed),
                offset,
                limit,
                &n,
                |r| format!("{} {} {}", r.name, r.module, r.status),
                generation,
            ),
            Table::LockInstalled => rows(
                a.map_or(&[][..], |x| &x.lock_installed),
                offset,
                limit,
                &n,
                |r| format!("{} {} {} {}", r.name, r.locator, r.status, r.source),
                generation,
            ),
            Table::Locked => rows(
                a.map_or(&[][..], |x| &x.locked),
                offset,
                limit,
                &n,
                |r| format!("{} {} {}", r.name, r.version, r.module),
                generation,
            ),
            Table::Edges => rows(
                a.map_or(&[][..], |x| &x.edges),
                offset,
                limit,
                &n,
                |r| format!("{} {} {}", r.dependency, r.source, r.status),
                generation,
            ),
            Table::Issues => rows(
                p.map_or(&[][..], |x| &x.issues),
                offset,
                limit,
                &n,
                |r| format!("{} {} {}", r.code, r.message, r.module),
                generation,
            ),
            Table::Checks => rows(
                p.map_or(&[][..], |x| &x.checks),
                offset,
                limit,
                &n,
                |r| format!("{} {} {}", r.tool, r.requirement, r.status),
                generation,
            ),
            Table::Steps => rows(
                p.map_or(&[][..], |x| &x.steps),
                offset,
                limit,
                &n,
                |r| format!("{} {} {}", r.manager, r.module, r.action),
                generation,
            ),
        }
    })
    .await
    .map_err(|_| lock_error())?
}
#[tauri::command]
pub(crate) fn dependency_targets() -> Vec<deps::Target> {
    deps::targets()
}
#[tauri::command]
pub(crate) async fn dependency_preset(
    target: String,
    version: Option<String>,
    framework_version: Option<String>,
    state: State<'_, AppState>,
) -> Result<deps::Plan, ApiError> {
    if target.len() > 100
        || version.as_ref().is_some_and(|x| x.len() > 100)
        || framework_version.as_ref().is_some_and(|x| x.len() > 100)
    {
        return Err(error());
    }
    let d = state.dependencies.clone();
    let cache = state.data_dir.join("catalog-cache.sqlite3");
    tauri::async_runtime::spawn_blocking(move || {
        let selected = deps::targets()
            .into_iter()
            .find(|x| x.id == target)
            .ok_or_else(error)?;
        if let Some(version) = version.as_ref() {
            let provider = selected.provider.clone().ok_or_else(error)?;
            let provider: devunison_catalog::Provider =
                serde_json::from_value(serde_json::Value::String(provider)).map_err(|_| error())?;
            let c = devunison_catalog::Cache::open(&cache).map_err(|_| error())?;
            let v = c
                .read(provider, devunison_catalog::now())
                .map_err(|_| error())?;
            if !v
                .snapshot
                .is_some_and(|s| s.releases.iter().any(|r| &r.version == version))
            {
                return Err(error());
            }
        }
        let framework_requirements = if let Some(version) = framework_version.as_ref() {
            let key = selected.framework_provider.as_ref().ok_or_else(error)?;
            let provider: devunison_catalog::Provider =
                serde_json::from_value(serde_json::Value::String(key.clone()))
                    .map_err(|_| error())?;
            let c = devunison_catalog::Cache::open(&cache).map_err(|_| error())?;
            let view = c
                .read(provider, devunison_catalog::now())
                .map_err(|_| error())?;
            Some(
                view.snapshot
                    .and_then(|s| s.releases.into_iter().find(|r| &r.version == version))
                    .ok_or_else(error)?
                    .requirements,
            )
        } else {
            None
        };
        let mut s = d.lock().map_err(|_| lock_error())?;
        s.scan_inventory(false);
        let i = &s.inventory.as_ref().ok_or_else(error)?.1;
        let mut plan = deps::preset_plan(&target, version.as_deref(), i).ok_or_else(error)?;
        if let Some(requirements) = framework_requirements {
            deps::apply_framework_requirements(
                &mut plan,
                &selected,
                version.as_deref(),
                &requirements,
                i,
            )
        }
        Ok(plan)
    })
    .await
    .map_err(|_| lock_error())?
}
#[tauri::command]
pub(crate) async fn dependency_smoke_fixture(
    state: State<'_, AppState>,
) -> Result<Summary, ApiError> {
    if !state.smoke {
        return Err(error());
    }
    let d = state.dependencies.clone();
    let root = state.data_dir.join("dependency-smoke-fixture");
    tauri::async_runtime::spawn_blocking(move||{
   use std::io::Write;
   std::fs::create_dir(&root).map_err(|_|error())?;
   for(name,contents)in [
    ("package.json",r#"{"name":"devunison-test","engines":{"node":">=20.0.0"},"packageManager":"npm@10.0.0","dependencies":{"react":"^19.0.0"},"scripts":{"postinstall":"must-not-run"}}"#),
    ("package-lock.json",r#"{"lockfileVersion":3,"packages":{"":{"dependencies":{"react":"^19.0.0"}},"node_modules/react":{"version":"19.0.0","dependencies":{"demo":"1.0.0"}},"node_modules/demo":{"version":"1.0.0"}}}"#),
    ("composer.json",r#"{"require":{"php":"^8.2","ext-mbstring":"*","laravel/framework":"^12.0"}}"#),
    ("pyproject.toml","[project]\nname='smoke'\nrequires-python='>=3.10'\ndependencies=['Django>=5']\n")
   ]{let mut f=std::fs::OpenOptions::new().write(true).create_new(true).open(root.join(name)).map_err(|_|error())?;f.write_all(contents.as_bytes()).map_err(|_|error())?}
   d.lock().map_err(|_|lock_error())?.scan(root)
 }).await.map_err(|_|lock_error())?
}

#[tauri::command]
pub(crate) async fn dependency_probe_candidate(
    app: AppHandle,
    generation: u64,
    path: String,
    tool: String,
    mode: String,
    state: State<'_, AppState>,
) -> Result<Summary, ApiError> {
    if path.len() > 2048 || tool.len() > 32 || !matches!(mode.as_str(), "clean" | "configured") {
        return Err(error());
    }
    let d = state.dependencies.clone();
    let scratch = state.data_dir.join("dependency-probes");
    tauri::async_runtime::spawn_blocking(move||{
        let mut s=d.try_lock().map_err(|_|error())?;
        if s.generation!=generation{return Err(error())}
        let c=s.inventory.as_ref().and_then(|(_,i)|i.candidates.iter().find(|c|c.path==path&&c.tool==tool)).cloned().ok_or_else(error)?;
        let p=deps::PreparedProbe::prepare(&c,&mode).map_err(|_|ApiError{code:"probe_unsupported",message:"This candidate cannot be probed safely. Wrappers, links, unknown executables and rustup proxies are not supported."})?;
        if let Some(a)=s.project.as_ref(){
            let root=a.root.trim_end_matches(['\\','/']).to_lowercase()+"\\";
            if p.path().to_string_lossy().to_lowercase().starts_with(&root){return Err(error())}
        }
        // Native user confirmation is outside the renderer. The renderer cannot supply executable args.
        let msg=format!("Run a fixed version diagnostic for {}?\n\nExecutable: {}\nSHA-256: {}\nMode: {}\n\nOnly continue if you trust this entire local installation (including DLLs and configuration). The hash is an identity fingerprint, not publisher authentication. Configured PHP mode loads locally configured extensions. This runs as your account, not in a security sandbox. No selected-project commands are executed.",tool,p.path().display(),p.sha256(),p.mode());
        if !app.dialog().message(msg).title("Approve local runtime diagnostic").buttons(tauri_plugin_dialog::MessageDialogButtons::YesNo).blocking_show(){return Ok(s.summary())}
        std::fs::create_dir_all(&scratch).map_err(|_|error())?;
        let result=p.run(&scratch);
        let (_,i)=s.inventory.as_mut().ok_or_else(error)?;
        i.probes.retain(|r|!(r.tool==result.tool&&r.path==result.path&&r.mode==result.mode));
        if i.probes.len()>=64{i.probes.remove(0);}
        i.probes.push(result);
        s.replan();s.generation=s.generation.wrapping_add(1);Ok(s.summary())
    }).await.map_err(|_|lock_error())?
}

#[tauri::command]
pub(crate) async fn dependency_resolve_npm(
    app: AppHandle,
    generation: u64,
    path: String,
    state: State<'_, AppState>,
) -> Result<Summary, ApiError> {
    if path.len() > 2048 {
        return Err(error());
    }
    let d = state.dependencies.clone();
    let scratch = state.data_dir.join("dependency-probes");
    tauri::async_runtime::spawn_blocking(move||{
        let mut s=d.try_lock().map_err(|_|error())?;
        if s.generation!=generation{return Err(error())}
        let a=s.project.as_ref().ok_or_else(error)?;
        let snapshot=deps::NpmSnapshot::prepare(a).map_err(|_|ApiError{code:"unsupported_snapshot",message:"The project changed or is outside the bounded registry/workspace npm v3 lock subset. Rescan and review workspace, registry, overrides and source references. No command was executed."})?;
        let c=s.inventory.as_ref().and_then(|(_,i)|i.candidates.iter().find(|c|c.path==path&&c.tool=="node")).cloned().ok_or_else(error)?;
        let p=deps::PreparedProbe::prepare(&c,"clean").map_err(|_|error())?;
        let root=a.root.trim_end_matches(['\\','/']).to_lowercase()+"\\";
        if p.path().to_string_lossy().to_lowercase().starts_with(&root){return Err(error())}
        let msg=format!("Validate this project's bounded npm lock snapshot?\n\nNode: {}\nExecutable SHA-256: {}\nManifest SHA-256: {}\nLock SHA-256: {}\nWorkspace count: {}\nWorkspace fingerprint: {}\n\nRuns the trusted Node/npm installation with fixed npm ci --dry-run --offline --ignore-scripts arguments in app-owned scratch. No original project scripts, configs or files are executed or modified. This is not a sandbox. Approve only a trusted complete Node/npm installation.",p.path().display(),p.sha256(),snapshot.manifest_sha256(),snapshot.lock_sha256(),snapshot.workspace_count(),snapshot.workspace_sha256().unwrap_or("none"));
        if !app.dialog().message(msg).title("Approve native npm lock validation").buttons(tauri_plugin_dialog::MessageDialogButtons::YesNo).blocking_show(){return Ok(s.summary())}
        std::fs::create_dir_all(&scratch).map_err(|_|error())?;
        s.resolution=Some(snapshot.run(p,&scratch));
        s.generation=s.generation.wrapping_add(1);Ok(s.summary())
    }).await.map_err(|_|lock_error())?
}

#[tauri::command]
pub(crate) async fn dependency_validate_composer(
    app: AppHandle,
    generation: u64,
    path: String,
    state: State<'_, AppState>,
) -> Result<Summary, ApiError> {
    if path.len() > 2048 {
        return Err(error());
    }
    let d = state.dependencies.clone();
    let scratch = state.data_dir.join("dependency-probes");
    tauri::async_runtime::spawn_blocking(move||{
  let mut s=d.try_lock().map_err(|_|error())?;
  if s.generation!=generation{return Err(error())}
  let a=s.project.as_ref().ok_or_else(error)?;
  let snap=deps::ComposerSnapshot::prepare(a).map_err(|_|ApiError{code:"unsupported_snapshot",message:"Composer snapshot is unsupported or changed. Rescan and review custom repositories, platform overrides, aliases and lock metadata. No commands were executed."})?;
  let c=s.inventory.as_ref().and_then(|(_,i)|i.candidates.iter().find(|c|c.path==path&&c.tool=="php")).ok_or_else(error)?;
  let php=deps::PreparedProbe::prepare(c,"configured").map_err(|_|error())?;
  let Some(file)=app.dialog().file().set_title("Select a trusted Composer PHAR").add_filter("Composer PHAR",&["phar"]).blocking_pick_file()else{return Ok(s.summary())};
  let phar=deps::ComposerPhar::prepare(&file.into_path().map_err(|_|error())?).map_err(|_|error())?;
  let root=a.root.trim_end_matches(['\\','/']).to_lowercase()+"\\";
  if [php.path(),phar.path()].iter().any(|p|p.to_string_lossy().to_lowercase().starts_with(&root)){return Err(error())}
  let msg=format!("Validate bounded Composer lock and PHP platform?\n\nPHP: {}\nSHA-256: {}\nComposer PHAR: {}\nSHA-256: {}\nManifest: {}\nLock: {}\n\nRuns a copy of the selected trusted PHAR with configured PHP, plugins/scripts disabled and network disabled best-effort. No original project files or package payloads executed or changed. PHP configuration and loaded extensions must be trusted. Not an OS sandbox.",php.path().display(),php.sha256(),phar.path().display(),phar.sha256(),snap.manifest_sha256(),snap.lock_sha256());
  if !app.dialog().message(msg).title("Approve native Composer validation").buttons(tauri_plugin_dialog::MessageDialogButtons::YesNo).blocking_show(){return Ok(s.summary())}
  std::fs::create_dir_all(&scratch).map_err(|_|error())?;
  s.resolution=Some(snap.run(php,phar,&scratch));s.generation=s.generation.wrapping_add(1);Ok(s.summary())
 }).await.map_err(|_|lock_error())?
}

#[tauri::command]
pub(crate) async fn dependency_validate_python(
    app: AppHandle,
    generation: u64,
    path: String,
    state: State<'_, AppState>,
) -> Result<Summary, ApiError> {
    if path.len() > 2048 {
        return Err(error());
    }
    let d = state.dependencies.clone();
    let scratch = state.data_dir.join("dependency-probes");
    tauri::async_runtime::spawn_blocking(move||{
  let mut s=d.try_lock().map_err(|_|error())?;if s.generation!=generation{return Err(error())}
  let a=s.project.as_ref().ok_or_else(error)?;
  let snap=deps::PythonMetadataSnapshot::prepare(a).map_err(|_|ApiError{code:"unsupported_snapshot",message:"A bounded root .venv with conventional dist-info metadata is required. Extended .pth/egg/link environments and private URL requirements need manual review. No command executed."})?;
  let c=s.inventory.as_ref().and_then(|(_,i)|i.candidates.iter().find(|c|c.path==path&&c.tool=="python")).ok_or_else(error)?;
  let python=deps::PreparedProbe::prepare(c,"clean").map_err(|_|error())?;
  let pip=deps::PipEntry::prepare(&python).map_err(|_|error())?;
  let root=a.root.trim_end_matches(['\\','/']).to_lowercase()+"\\";
  if python.path().to_string_lossy().to_lowercase().starts_with(&root){return Err(error())}
  let msg=format!("Check captured Python distribution metadata using trusted base Python?\n\nPython: {}\nSHA-256: {}\npip entry: {}\nSHA-256: {}\nDistributions: {}\nMetadata fingerprint: {}\n\nRuns trusted base pip with isolated Python flags on copied metadata only. Does not activate .venv, load project packages or install anything. Marker context is selected base Python, not proof of actual project interpreter. Trust the full base runtime and pip installation.",python.path().display(),python.sha256(),pip.path().display(),pip.sha256(),snap.count(),snap.sha256());
  if !app.dialog().message(msg).title("Approve native pip metadata verification").buttons(tauri_plugin_dialog::MessageDialogButtons::YesNo).blocking_show(){return Ok(s.summary())}
  std::fs::create_dir_all(&scratch).map_err(|_|error())?;
  s.resolution=Some(snap.run(python,pip,&scratch));s.generation=s.generation.wrapping_add(1);Ok(s.summary())
 }).await.map_err(|_|lock_error())?
}

#[tauri::command]
pub(crate) async fn dependency_validate_pnpm(
    app: AppHandle,
    generation: u64,
    path: String,
    state: State<'_, AppState>,
) -> Result<Summary, ApiError> {
    if path.len() > 2048 {
        return Err(error());
    }
    let d = state.dependencies.clone();
    let scratch = state.data_dir.join("dependency-probes");
    tauri::async_runtime::spawn_blocking(move||{
  let mut s=d.try_lock().map_err(|_|error())?;
  if s.generation!=generation{return Err(error())}
  let a=s.project.as_ref().ok_or_else(error)?;
  let snap=deps::PnpmSnapshot::prepare(a).map_err(|_|ApiError{code:"unsupported_snapshot",message:"Only bounded registry-only single-importer pnpm v9 locks with supported settings and pnpm v10 are eligible. Rescan and review references, overrides and workspace/config files. No commands executed."})?;
  let c=s.inventory.as_ref().and_then(|(_,i)|i.candidates.iter().find(|c|c.path==path&&c.tool=="node")).ok_or_else(error)?;
  let node=deps::PreparedProbe::prepare(c,"clean").map_err(|_|error())?;
  let Some(file)=app.dialog().file().set_title("Select trusted pnpm v10 dist/pnpm.cjs").add_filter("CommonJS bundle",&["cjs"]).blocking_pick_file()else{return Ok(s.summary())};
  let pnpm=deps::PnpmEntry::prepare(&file.into_path().map_err(|_|error())?).map_err(|_|error())?;
  let root=a.root.trim_end_matches(['\\','/']).to_lowercase()+"\\";
  if [node.path(),pnpm.path()].iter().any(|p|p.to_string_lossy().to_lowercase().starts_with(&root)){return Err(error())}
  let msg=format!("Validate bounded pnpm v9 lock using trusted pnpm v10?\n\nNode: {}\nSHA-256: {}\npnpm bundle: {}\nSHA-256: {}\nManifest: {}\nLock: {}\n\nRuns frozen lock-only verification in app-owned scratch with offline mode and scripts/pnpmfile disabled. No package payload or original project scripts executed. Trust the complete selected Node and pnpm distribution. Not an OS sandbox or installation readiness check.",node.path().display(),node.sha256(),pnpm.path().display(),pnpm.sha256(),snap.manifest_sha256(),snap.lock_sha256());
  if !app.dialog().message(msg).title("Approve native pnpm lock validation").buttons(tauri_plugin_dialog::MessageDialogButtons::YesNo).blocking_show(){return Ok(s.summary())}
  std::fs::create_dir_all(&scratch).map_err(|_|error())?;
  s.resolution=Some(snap.run(node,pnpm,&scratch));s.generation=s.generation.wrapping_add(1);Ok(s.summary())
 }).await.map_err(|_|lock_error())?
}

#[tauri::command]
pub(crate) async fn dependency_validate_yarn(
    app: AppHandle,
    generation: u64,
    path: String,
    state: State<'_, AppState>,
) -> Result<Summary, ApiError> {
    if path.len() > 2048 {
        return Err(error());
    }
    let d = state.dependencies.clone();
    let scratch = state.data_dir.join("dependency-probes");
    tauri::async_runtime::spawn_blocking(move||{
 let mut s=d.try_lock().map_err(|_|error())?;
 if s.generation!=generation{return Err(error())}
 let a=s.project.as_ref().ok_or_else(error)?;
 let snap=deps::YarnSnapshot::prepare(a).map_err(|_|ApiError{code:"unsupported_snapshot",message:"Only a bounded Yarn v4, lock v8 registry-only single-root snapshot with no custom configs is eligible. No commands executed."})?;
 let c=s.inventory.as_ref().and_then(|(_,i)|i.candidates.iter().find(|c|c.path==path&&c.tool=="node")).ok_or_else(error)?;
 let node=deps::PreparedProbe::prepare(c,"clean").map_err(|_|error())?;
 let Some(file)=app.dialog().file().set_title("Select trusted standalone Yarn v4 bundle").add_filter("Yarn bundle",&["js","cjs"]).blocking_pick_file()else{return Ok(s.summary())};
 let yarn=deps::YarnEntry::prepare(&file.into_path().map_err(|_|error())?).map_err(|_|error())?;
 let root=a.root.trim_end_matches(['\\','/']).to_lowercase()+"\\";
 if [node.path(),yarn.path()].iter().any(|p|p.to_string_lossy().to_lowercase().starts_with(&root)){return Err(error())}
 let msg=format!("Validate Yarn v4 lock v8?\n\nNode: {}\nSHA-256: {}\nYarn bundle: {}\nSHA-256: {}\nManifest: {}\nLock: {}\n\nRuns offline lock regeneration in app-owned scratch with scripts disabled. Original project files are not used for execution. Only approve a trusted standalone bundle and Node installation. Not an OS sandbox or package integrity check.",node.path().display(),node.sha256(),yarn.path().display(),yarn.sha256(),snap.manifest_sha256(),snap.lock_sha256());
 if !app.dialog().message(msg).title("Approve Yarn lock validation").buttons(tauri_plugin_dialog::MessageDialogButtons::YesNo).blocking_show(){return Ok(s.summary())}
 std::fs::create_dir_all(&scratch).map_err(|_|error())?;
 s.resolution=Some(snap.run(node,yarn,&scratch));s.generation=s.generation.wrapping_add(1);Ok(s.summary())
 }).await.map_err(|_|lock_error())?
}

#[tauri::command]
pub(crate) async fn dependency_validate_go(
    app: AppHandle,
    generation: u64,
    path: String,
    state: State<'_, AppState>,
) -> Result<Summary, ApiError> {
    if path.len() > 2048 {
        return Err(error());
    }
    let d = state.dependencies.clone();
    let scratch = state.data_dir.join("dependency-probes");
    tauri::async_runtime::spawn_blocking(move||{
 let mut s=d.try_lock().map_err(|_|error())?;
 if s.generation!=generation{return Err(error())}
 let a=s.project.as_ref().ok_or_else(error)?;
 let snap=deps::GoSnapshot::prepare(a).map_err(|_|ApiError{code:"unsupported_snapshot",message:"Go graph validation requires a single local go.mod, supported directives, and go.sum checksums for direct modules. Workspaces and replace directives require separate review."})?;
 let candidate=if path.is_empty(){
  let Some(file)=app.dialog().file().set_title("Select trusted Go SDK go.exe").add_filter("Go executable",&["exe"]).blocking_pick_file()else{return Ok(s.summary())};
  deps::Candidate{tool:"go".into(),path:file.into_path().map_err(|_|error())?.to_string_lossy().into_owned(),architecture:None,version:None,evidence:"native picker".into(),wrapper:false}
 }else{s.inventory.as_ref().and_then(|(_,i)|i.candidates.iter().find(|c|c.path==path&&c.tool=="go")).cloned().ok_or_else(error)?};
 let go=deps::PreparedProbe::prepare(&candidate,"clean").map_err(|_|error())?;
 let root=a.root.trim_end_matches(['\\','/']).to_lowercase()+"\\";
 if go.path().to_string_lossy().to_lowercase().starts_with(&root){return Err(error())}
 let selected=if snap.needs_cache(){
  let Some(folder)=app.dialog().file().set_title("Select trusted GOMODCACHE root (contains cache/download)").blocking_pick_folder()else{return Ok(s.summary())};
  Some(folder.into_path().map_err(|_|error())?)
 }else{None};
 let cache=snap.cache(selected.as_deref()).map_err(|_|ApiError{code:"go_cache_review",message:"Could not find or checksum-verify required cached go.mod files. Select the actual GOMODCACHE containing cache/download. No project commands were executed."})?;
 let msg=format!("Validate Go module graph offline?\n\nGo SDK: {}\nSHA-256: {}\nManifest: {}\ngo.sum: {}\nCached metadata entries: {}\nCache fingerprint: {}\nCache root: {}\n\nOnly checksum-matched .mod metadata is copied to scratch. Go runs with network and toolchain downloads disabled. No source compilation or original project writes. Approve only a trusted Go SDK.",go.path().display(),go.sha256(),snap.manifest_sha256(),snap.lock_sha256(),cache.count(),cache.sha256(),cache.root().display());
 if !app.dialog().message(msg).title("Approve Go module graph").buttons(tauri_plugin_dialog::MessageDialogButtons::YesNo).blocking_show(){return Ok(s.summary())}
 std::fs::create_dir_all(&scratch).map_err(|_|error())?;
 s.resolution=Some(snap.run(go,cache,&scratch));s.generation=s.generation.wrapping_add(1);Ok(s.summary())
 }).await.map_err(|_|lock_error())?
}

#[tauri::command]
pub(crate) async fn dependency_validate_bun(
    app: AppHandle,
    generation: u64,
    path: String,
    state: State<'_, AppState>,
) -> Result<Summary, ApiError> {
    if path.len() > 2048 {
        return Err(error());
    }
    let d = state.dependencies.clone();
    let scratch = state.data_dir.join("dependency-probes");
    tauri::async_runtime::spawn_blocking(move||{
 let mut s=d.try_lock().map_err(|_|error())?;
 if s.generation!=generation{return Err(error())}
 let a=s.project.as_ref().ok_or_else(error)?;
 let snap=deps::BunSnapshot::prepare(a).map_err(|_|ApiError{code:"unsupported_snapshot",message:"Bun verification requires a single-root registry-only text lock v2 with supported settings and no custom config. No commands executed."})?;
 let c=if path.is_empty(){
  let Some(f)=app.dialog().file().set_title("Select trusted Bun executable").add_filter("Bun executable",&["exe"]).blocking_pick_file()else{return Ok(s.summary())};
  deps::Candidate{tool:"bun".into(),path:f.into_path().map_err(|_|error())?.to_string_lossy().into_owned(),architecture:None,version:None,evidence:"native picker".into(),wrapper:false}
 }else{s.inventory.as_ref().and_then(|(_,i)|i.candidates.iter().find(|c|c.path==path&&c.tool=="bun")).cloned().ok_or_else(error)?};
 let bun=deps::PreparedProbe::prepare(&c,"clean").map_err(|_|error())?;
 let root=a.root.trim_end_matches(['\\','/']).to_lowercase()+"\\";
 if bun.path().to_string_lossy().to_lowercase().starts_with(&root){return Err(error())}
 let msg=format!("Verify Bun frozen text lock offline?\n\nBun: {}\nSHA-256: {}\nManifest: {}\nLock: {}\n\nDry-run, network disabled, scripts disabled. Only sanitized snapshots run in app-owned scratch. No package installation or project changes. Approve only a trusted Bun executable.",bun.path().display(),bun.sha256(),snap.manifest_sha256(),snap.lock_sha256());
 if !app.dialog().message(msg).title("Approve Bun lock verification").buttons(tauri_plugin_dialog::MessageDialogButtons::YesNo).blocking_show(){return Ok(s.summary())}
 std::fs::create_dir_all(&scratch).map_err(|_|error())?;
 s.resolution=Some(snap.run(bun,&scratch));s.generation=s.generation.wrapping_add(1);Ok(s.summary())
 }).await.map_err(|_|lock_error())?
}
