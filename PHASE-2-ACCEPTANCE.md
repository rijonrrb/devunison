# Phase 2 — Windows foundation acceptance (COMPLETE)
Date: 2026-12-03. Windows-first. Code verified at 8b0df3461ba4d0445740c0c61db76596900c3f51. Hosted CI: https://github.com/rijonrrb/devunison/actions/runs/47081082202 (success, verify job 3m49s). No stable release; macOS native work deferred.
| Gate | Evidence |
|---|---|
| Rust workspace and lockfile | PASS; core/platform/storage/desktop crates, pinned direct dependencies, Cargo.lock |
| Frontend | PASS; npm ci with lifecycle scripts disabled, Prettier, 5 model tests, strict TS, Vite build |
| Rust | PASS; fmt, clippy -D warnings, 13 unit tests (3 core, 2 platform, 8 storage), linked desktop debug executable |
| Windows native WebView | PASS three runs; rendered DOM, valid theme roundtrip, invalid theme rejection, registered-but-ungranted IPC denial, unknown IPC denial |
| SQLite | PASS; fresh v2, v1 migration preserving preference, future schema refusal, rollback, bounded activity, invalid value rejection, disk reopen |
| Native visual QA | PASS targeted light/dark window inspection after contrast fix; screenshots local only, no full accessibility audit |
| Platform portability | PASS contract mock and cfg-separated Windows API; macOS native memory unsupported and not tested |
| Local security and dependency review | PASS scoped IPC, local CSP, no shell/filesystem/network plugins, no secrets in local state; npm audit 0 known; OSV 442 lock entries, three flagged packages absent from Windows x64 tree; not a full audit |
| Hosted Windows clean CI | PASS exact code commit above, all workflow steps successful |
| Repository | PASS code branch and lockfiles reviewed, no local cache/db/binary committed; closure docs only after verified code |
## Resolved findings
Initial hosted CI failed on CRLF/LF formatting; repository-level .gitattributes and Prettier policy fixed at cde82f5. Visual QA found low-contrast primary button in system light theme; fixed 8b0df34 and re-tested. Hosted CI warns pinned checkout/setup-node v4 use deprecated Node20 runtime forced to Node24; no failure, upgrade and revalidate in a future CI maintenance change.
## Remaining scope, not phase-2 completion gaps
Real installers, runtime/dependency management, catalog, full hardware checker, native credential store, service/database/cloud integrations, signed app/release, full SBOM/security audit, consumer Windows11/ARM64 and macOS testing are separate future gates. No claims of macOS or stable release. Full product performance not benchmarked.
Decision: Phase 2 COMPLETE for the Windows-first foundation gate. Phase 3 technology catalog and live version discovery READY.
Evidence: TEST-RESULTS.md, research/phase-2/local-results.json, dependency-review.md, visual-qa.md.
