# DevUnison
MIT open-source Universal Developer Control Center. Windows-first desktop application with Rust, Tauri 2, React/TypeScript and portable shared core for future macOS.
## Current state
Phases 1–3 Windows-first baseline implemented. The app has a live host dashboard, local activity, persistent appearance preferences, a technology catalog, nine official release adapters, version filters, conditional HTTP and offline metadata caching. Other modules are planned. Phase 4 Windows system inventory and compatibility implemented and locally tested; hosted CI/integration pending. No stable installer/release.
[Successful Windows CI](https://github.com/rijonrrb/devunison/actions/runs/47081082202) on tested foundation code 8b0df34.
## Run on Windows
Prerequisites: Rust/MSVC and WebView2 per [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/), Node 26.13.0 tested (npm 11.20.0), Rust 1.100.0 tested. Use an existing compatible toolchain, do not silently install global tools.
From the repository root:
```powershell
.\scripts\run-dev.ps1
```
Uses project-local Cargo/npm cache, temp, app data and WebView2 folder on the selected drive, installs locked npm project dependencies with lifecycle scripts disabled, builds frontend and runs the native app. First build needs internet. No system-wide installs by script.
Already built: set DEVUNISON_DATA_DIR and WEBVIEW2_USER_DATA_FOLDER to absolute local development paths and launch target\debug\devunison-desktop.exe. Debug development build, not an installer.
## Verify
npm ci --ignore-scripts; npm run format:check; npm test; npm run build; cargo fmt --all -- --check; cargo clippy --locked --workspace --all-targets -- -D warnings; cargo test --locked --workspace; cargo build --locked -p devunison-desktop; .\scripts\smoke-windows.ps1. Use project-local cache/temp as in run-dev.
[Roadmap](ROADMAP.md) | [Architecture](ARCHITECTURE.md) | [Phase 2 acceptance](PHASE-2-ACCEPTANCE.md) | [Phase 3 acceptance](PHASE-3-ACCEPTANCE.md) | [Catalog provider contract](CATALOG-PROVIDER-CONTRACT.md) | [Phase 4 acceptance](PHASE-4-ACCEPTANCE.md) | [Test evidence](TEST-RESULTS.md) | [Status](DEVELOPMENT-STATUS.md)

## Phase 5 development preview
Read-only dependency inventory, native local folder selection, static manifest/lock graph evidence, and setup planning are implemented in the development branch. Native resolution and installation are not yet available. See [Phase 5 acceptance](PHASE-5-ACCEPTANCE.md).

Phase 5 verification update: explicitly approved runtime/extension diagnostics, installed package metadata, and bounded native npm offline lock/workspace validation are now implemented on the development branch. Other native resolver adapters remain open. See [verification report](research/phase-5/VERIFICATION.md).
