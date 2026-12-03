# Phase 2 — Windows foundation acceptance
Status: local implementation and acceptance passed; clean Windows GitHub CI pending. No stable release. macOS native work deferred.
| Gate | Evidence |
|---|---|
| Rust workspace and lockfile | PASS; core/platform/storage/desktop crates, pinned direct dependencies, Cargo.lock |
| Frontend | PASS; npm install with lifecycle scripts disabled, locked versions, Prettier, 5 model tests, strict TS, Vite build |
| Rust | PASS; fmt, clippy -D warnings, 13 unit tests (3 core, 2 platform, 8 storage), linked desktop debug executable |
| Windows native WebView | PASS twice; rendered DOM, theme persistence, invalid theme rejection, denied registered-but-ungranted IPC, unknown IPC rejected |
| SQLite | PASS; fresh v2, v1 migration, future schema refusal, rollback, bounded activity, invalid value rejection, disk reopen |
| Platform portability | PASS contract mock and cfg-separated Windows native API; macOS native memory unsupported, not tested |
| Local security review | PASS scoped IPC, local-only CSP, no shell/filesystem/network plugin, no secrets in state, restricted smoke mode; not a full security audit |
| Clean hosted Windows CI | PENDING until actual successful run |
| Actual product functionality beyond foundation | DEFERRED to phases 3–12 |
Actual test evidence: research/phase-2/local-results.json and TEST-RESULTS.md. Use Windows CI run URL to finalize this gate. Never mark a pending CI check as passed. Native installer, runtime management, credentials, and database connections not enabled.
