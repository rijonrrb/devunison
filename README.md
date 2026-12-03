# DevUnison
MIT open-source Universal Developer Control Center. Windows-first desktop application with Rust, Tauri 2, React/TypeScript and a portable shared core for later macOS work.
## Current state
Phase 1 research complete; Phase 2 local Windows foundation working, hosted CI gate pending. The initial app has a live host dashboard, local activity and persisted appearance preferences. Other modules are labeled planned, not yet implemented. No stable installer/release.
## Run on Windows
Prerequisites: Rust/MSVC and WebView2 per [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/), Node 26.13.0 tested (npm 11.20.0), matching Rust 1.100.0 tested. Use an existing compatible toolchain, do not silently install global tools. From the repo root:
```powershell
.\scripts\run-dev.ps1
```
The script uses project-local Cargo/npm cache, temp, app data and WebView2 folder on the selected drive, installs locked npm project dependencies with lifecycle scripts disabled, builds frontend then runs the native app. First build needs internet for Rust and npm dependencies. No system-wide installs.
If already built, use the script or set DEVUNISON_DATA_DIR and WEBVIEW2_USER_DATA_FOLDER to absolute local development paths and launch target\debug\devunison-desktop.exe. The executable is a debug development build, not an installer.
## Verify
npm ci --ignore-scripts; npm run format:check; npm test; npm run build; cargo fmt --all -- --check; cargo clippy --locked --workspace --all-targets -- -D warnings; cargo test --locked --workspace; cargo build --locked -p devunison-desktop; .\scripts\smoke-windows.ps1. Use project-local cache/temp as in run-dev.
[Roadmap](ROADMAP.md) | [Architecture](ARCHITECTURE.md) | [Phase 2 acceptance](PHASE-2-ACCEPTANCE.md) | [Test evidence](TEST-RESULTS.md) | [Status](DEVELOPMENT-STATUS.md)
