# Phase 5 exact lock graph and native pnpm checkpoint — 2026-12-04
## Scope and sources
Acceptance remains unchanged. Phase 5 stays open; Phase 6 has not started. Previous metadata commit 710653f hosted Windows CI run 47299251323 succeeded.
Research: https://doc.rust-lang.org/cargo/commands/cargo-metadata.html ; https://pnpm.io/lockfile-format ; https://pnpm.io/settings ; https://pnpm.io/errors ; https://learn.microsoft.com/en-us/windows/win32/secauthz/appcontainer-isolation ; https://learn.microsoft.com/en-us/windows/win32/secauthz/implementing-an-appcontainer .
## Exact lock graph
- Cargo: preserves version- and source-qualified identities instead of discarding qualifications. Raw private repository source identifiers are not surfaced in IPC. Duplicated or missing identities remain ambiguous/unresolved. Source-local locators; graph evidence, not selected feature/target resolution.
- NuGet: resolve case-insensitive package identity only within the same target framework. Package constraints, MSBuild evaluation, transitive target selection and project references still require native validation.
- pnpm v9: distinct peer-context snapshot rows with exact lock reference lookup; reject/flag unsupported local/link/alias references; importer and override validation still limited. Older formats retain conservative inventory.
- DevUnison real Cargo.lock scan: 524 entries, 1,637 exact references. Owner-operated trusted Cargo metadata --locked --offline --filter-platform x86_64-pc-windows-msvc: 352 nodes, 933 unique package name/version pair edges. 933/933 native edges present in static lock graph; lock hash unchanged. This is not an in-app Cargo resolver or cross-target proof.
## Native pnpm
- Explicit native file picker for trusted pnpm v10 dist/pnpm.cjs and selected detected Node executable; consent shows SHA-256 fingerprints and manifest/lock hashes. Registry-only single-importer v9 snapshots; exact reference and package identity checks. Workspaces, custom settings, patches, overrides, local/git/private references, competing managers and pnpmfile/config files rejected. Sanitized project manifest excludes scripts, unsafe paths and other metadata.
- Native pnpm install --lockfile-only --offline --frozen-lockfile --ignore-scripts --ignore-pnpmfile, no automatic manager downloads, app-owned isolated environment and Windows creation-time Job Object. No package payload/installation claim, no complete publisher/tree authentication, no OS/network sandbox. Source hashes bound to previous scan.
- Test-only official pnpm 10.28.0 distribution from npm registry; HTTPS and npm-published SHA-512 checked before bounded extraction into E drive. No global software install or PATH changes. SHA-512 validates consistency with registry metadata, not independent publisher signing.
- 9/9 synthetic native fixture outcomes: empty, registry and peer-context valid; stale, missing reference, multi-importer, private URL, manager pin mismatch and pnpmfile rejected; all input file hashes unchanged. Synthetic integrity values test lock consistency only and never authorize real payloads.
- Reproduce using scripts/phase5-pnpm-qa.py with trusted Node and matching pnpm 10.28.0 dist bundle. Native UI approval dialog compiles; its manual yes/no end-to-end workflow remains untested.
## Regression
116 Rust workspace tests (42 dependency, 39 catalog, 22 core, 5 platform, 8 storage); 7 frontend; 25 Windows WebView smoke checks; formatting, strict Clippy, TypeScript, desktop build, diff check passed. Nine native pnpm fixtures passed before final small reserved-property-name hardening; final workspace tests and build passed after hardening. New CI pending after push.
## Remaining acceptance gates
- Native Yarn/Bun, full pnpm workspace and newer format support, full pip/uv/Poetry lock resolution, Cargo/Go/Maven/Gradle/NuGet/Dart/Ruby/native adapters. Scoped native npm/Composer/pip/pnpm do not establish universal install readiness.
- Dynamic workspaces, private registry references, local/git dependencies, full conditional feature/marker/target graph and installed transitive evidence.
- Hostile tool tests, stronger publisher/tree validation, true OS isolation and scratch lifecycle/cleanup. AppContainer requires a separate ACL/capability/profile design and validated availability; no system settings changed or sandbox capability claimed.
- Catalog source gaps (LÖVE, reference-only sources, actual daily soak), Windows ARM64/macOS verification deferred as previously agreed.
- Broad real-world project coverage and manual approval paths. Do not mark Phase 5 complete.
