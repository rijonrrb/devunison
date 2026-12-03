# Licensing baseline — 2026-12-03
DevUnison MIT retained. 31 public upstream GitHub license metadata records in research/probes/results-license-metadata.json; screening, not exact-version legal clearance. NOASSERTION and dual licenses require actual license texts before reuse.
- Core: Tauri and uv MIT/Apache-2.0; Tokio MIT; reqwest, rusqlite, keyring, SQLx permissive metadata. Check pinned versions/transitive dependencies.
- Runtime: mise/asdf/nvm/nvm-windows/pyenv/pyenv-win MIT, SDKMAN and rustup Apache metadata. fnm GPL-3.0: do not incorporate code into MIT core without separate license review. Volta NOASSERTION. Unix-oriented tools not presumed native Windows. Optional external providers, not mandatory.
- Installers: WinGet MIT, Homebrew BSD-2-Clause, Scoop/Chocolatey NOASSERTION; payloads have separate license.
- XAMPP component-specific terms https://www.apachefriends.org/ ; Laragon noncommercial unlicensed and commercial terms https://laragon.org/eula ; WampServer https://www.wampserver.com/en/ ; MAMP free/Pro terms https://www.mamp.info/en/terms-of-service/ ; Herd free/Pro https://herd.laravel.com/docs/windows/getting-started/installation . Existing authorized installation integration only. No proprietary copying or redistribution.
- docker/cli and Podman Apache-2.0; Docker Desktop separate terms https://docs.docker.com/subscription-billing/desktop-license/ ; no auto acceptance or payment.
- DBeaver Apache-2.0, Beekeeper GPL/commercial split, phpMyAdmin GPL-2.0 metadata, pgAdmin/Adminer NOASSERTION, TablePlus proprietary https://tableplus.com/legal . Independently implement database UI; do not reverse engineer proprietary products.
- SQLx/Tiberius/MongoDB driver metadata permissive, redis-rs NOASSERTION. Exact engine/driver/distribution terms before bundling, especially Redis, MongoDB, MySQL, SQL Server. Neon/Supabase API terms and account scope. No paid resources by default.
Release gate: pin asset/version, exact license and notice, transitive SBOM, redistribution permission, trademark and security review. Unknown terms block bundling. No third-party source copied.

## Phase 2 pinned direct metadata
Reviewed Rust and npm manifests for exact installed direct versions, see research/phase-2/dependency-review.md. Permissive metadata; full transitive/SQLite notices and SBOM before redistribution. No bundled third-party runtime installers.

## Phase 4
Windows bindings 0.62.2 and windows-sys 0.61.2 use existing registry packages; package set/checksums unchanged versus Phase 3. Both Microsoft windows-rs packages declare MIT OR Apache-2.0. System APIs and installed NVIDIA SMI queried; no vendor binaries redistributed. Full SBOM remains release gate.

## Phase 5
New direct dependencies node-semver 2.2.0, pep440_rs 0.7.3, serde-saphyr 2.2.0, Tauri dialog 2.8.4; existing quick-xml, TOML, semver and sha2 reused. New package licensing checked against downloaded Cargo manifests where available; see research/phase-5/dependency-review.json. No proprietary project or installer binaries distributed. Complete license notices and SBOM required before production distribution.
