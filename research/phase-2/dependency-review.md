# Phase 2 dependency and security evidence — 2026-12-03
This review covers the pinned foundation at 8b0df34; it is not a release security audit or a full SBOM/legal review.
## npm
npm audit --json returned exit 0 and 0 known vulnerabilities (including dev dependencies; 84 total reported by npm). npm project dependency installation used --ignore-scripts.
Direct license metadata from installed package manifests:
- React/react-dom 19.3.1 MIT; @types/react 19.3.3 MIT; @types/react-dom 19.3.0 MIT.
- Tauri JS API 2.13.0 Apache-2.0 OR MIT.
- Vite 8.4.1 and plugin-react 6.3.1 MIT.
- Tailwind and Vite plugin 4.3.5 MIT.
- TypeScript 5.9.3 Apache-2.0; Prettier 3.10.2 MIT.
## Rust
Pinned direct crates, cached Cargo.toml metadata: rusqlite 0.43.0 MIT; serde 1.0.229, serde_json 1.0.154, thiserror 2.0.21, windows-sys 0.61.2 MIT OR Apache-2.0; tauri 2.12.7 and tauri-build 2.7.6 Apache-2.0 OR MIT. Bundled SQLite third-party terms and all transitives still need release notices/SBOM.
OSV querybatch (https://api.osv.dev/v1/querybatch) succeeded for 442 registry entries in Cargo.lock. Four records on three packages:
- chrono 0.4.45: RUSTSEC-2026-0543 (maintenance advisory).
- glib 0.18.5: RUSTSEC-2024-0429 and GHSA-wrw7-89jp-8q8g (alias records, VariantStrIter unsoundness, fixed 0.20).
- proc-macro-error 1.0.4: RUSTSEC-2024-0370 (maintenance advisory).
Each exact version was checked using cargo tree --locked --target x86_64-pc-windows-msvc -i package@version; all three returned nothing to print. These lockfile entries are not in the current Windows x64 dependency graph. Do not claim the entire lockfile is advisory-free. Review/update affected target-specific dependencies before enabling other platforms. No cargo-audit installed locally; OSV is the actual scanner used. Recheck advisory databases at release.
## Security scope
Native WebView IPC test demonstrated rejection of registered-but-ungranted restricted_probe and unknown command; invalid theme payload rejected. Fixed local SQLite paths, typed parameters, no general shell/file access, no remote origins, no credentials handled in phase 2. Further adversarial, updater, installer and provider tests mandatory.
## Environment side effect
All new project dependency caches, app/test data and build outputs intentionally placed under E project directory; existing Cargo registry copied from its old location. The attempted rust-toolchain.toml version pin caused Rustup to download a version-specific 1.100.0 toolchain under its configured default home. Pin file was removed; existing stable default stayed active; no global PATH, registry or OS settings changed. No automatic removal of that toolchain; avoid further auto-install on owner machine.
