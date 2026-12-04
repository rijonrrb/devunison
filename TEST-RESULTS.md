# Phase 1 feasibility test results — 2026-12-03
Environment: Windows x64, existing Node v26.13.0, Rust 1.100.0/MSVC, Python SQLite 3.53.4. All probes confined to E:\DevUnison\research\probes; no new dependency installation, external DB access, registry/PATH/system settings change. Probes are not product source code.

## Final observed results
| Probe | Result |
|---|---|
| HTTP Range resume (206, ETag, matching SHA256) | PASS |
| Changed validator (200 full response, restart) | PASS |
| Corruption detection (SHA256 mismatch) | PASS |
| Child environment isolation (Node) | PASS |
| Owned child termination | PASS |
| Node public release JSON | PASS: 886 entries; first v27.0.0-alpha.0.2.0; stable/LTS v26.14.0 in returned feed |
| Go public release JSON | PASS: 371 entries; Windows amd64 SHA256 available |
| .NET index | PASS: 14 channel entries |
| Temurin JDK21 Windows x64 | PASS: 1 record with link and checksum |
| Flutter Windows archive | PASS: 752 records |
| Flutter macOS archive | PASS: 1029 records |
| Composer versions | PASS: stable record 2.11.3 |
| Rust std compile and OS target test | PASS |
| Rust child environment isolation | PASS |
| SQLite disposable database rollback, parameterized read, read-only write rejection | PASS (3 checks in one probe) |

Final tally: 12/12 Node probe cases, 2/2 Rust tests, 3/3 SQLite assertions/checks = 17 checks across different tools. This is not an application test suite. SQLite was tested via Python stdlib, not chosen Rust driver. HTTP tested against a tiny local fixture, not a real binary download; child termination does not establish tree cleanup. Release feed counts are snapshots, not universal coverage.

## Failures found and resolved
Initial run: 10/12 Node tests; both Flutter endpoints returned 404. Corrected obsolete/wrong path from flutter_infra_release/flutter/releases/ to flutter_infra_release/releases/. Second run: 11/12; Node stable filter test had an overescaped regex introduced in editing. Replaced it with explicit numeric character classes; final run 12/12. Important product risk: release index first item may be alpha, not stable. Separate channel semantics. Preserve these failures rather than pretending the first run passed.

## Reproduce
From repo root: node research/probes/feasibility.mjs (public network endpoints and local loopback); create research/probes/local-build then rustc --test research/probes/platform.rs -o research/probes/local-build/platform-test.exe and run it; python research/probes/sqlite_probe.py (requires local-build directory). No third-party packages. Build outputs ignored. JSON evidence committed for final Node and SQLite runs. Rust observed console summary: 2 passed, 0 failed, 0 ignored, finished in 0.05s. No macOS, Windows ARM64, installer, Tauri, real database or security audit run yet.

## Checkpoint 3 — additional Windows probes
- Node v26.14.0 win-x64/node.exe official download: 99,791,176 bytes, SHA256 14c768f33959dd5678c37be4d8c31784f6821dedd3b7fe49831858d6d1345623 matched upstream and local reread. Existing v26.13.0 unchanged, absolute path execution, loopback response, owned stop. Five checks PASS. Detached signature not verified; not a full installer test.
- PHP -S and Python http.server disposable fixtures: served response + owned stop (four checks); Python venv without pip prefix isolation (one check). PASS. Not framework dependency installation or process-tree proof.
- Tauri 2.12.7 native Wry Builder offline cargo check exit 0, 123.92s. Existing Cargo cache on C reused; target/temp on E. Not full linked desktop launch. Repro source in research/probes/tauri-check, Cargo.lock copied from check. Set CARGO_TARGET_DIR to research/probes/local-build before running cargo check --locked --offline with cached dependencies.
- Cumulative 17 prior + 5 portable Node + 5 runner/venv + 1 Tauri check = 28 mixed research checks, not application tests. No system setting/global install changes. Windows 11 clean CI/VM, GUI launch, real installers, signed chain, process trees and DB integration are mandatory delivery gates. macOS deferred.

## Phase 2 local Windows verification
13 Rust tests (core 3, platform 2, storage 8) passed; 5 frontend model tests passed; Rust fmt and Clippy -D warnings, Prettier, strict TS, Vite, native debug build passed. WebView2 actual embedded UI smoke passed twice: dashboard rendered, theme persisted, invalid theme rejected, ungranted registered command denied, unknown command denied. Disk reopen preserves theme and event. No macOS, installer, full security audit, or future providers tested. Raw summary research/phase-2/local-results.json. Hosted CI gate pending.

## Phase 2 final acceptance
Hosted clean Windows CI passed exact code 8b0df34: https://github.com/rijonrrb/devunison/actions/runs/47081082202 (verify job 3m49s). Initial CI failed on Windows line endings, fixed via repository policy cde82f5; visual contrast fix 8b0df34 validated in local rebuilt smoke. Local 13 Rust + 5 frontend + 5 WebView checks, final smoke passed; actual native light/dark windows visually reviewed. No macOS, installer, real provider or full accessibility/security tests. CI action runtime deprecation warning nonblocking and tracked.

## Phase 3 final hardening recheck
8eb222b: 41 Rust tests, 5 frontend tests, 9 native smoke checks passed. Conditional feed cache and exhausted quota handling tested with local HTTP fixtures. Live recheck 8 fresh + Composer stale with 100 last-good records; website export and offline reload passed. Final hosted CI https://github.com/rijonrrb/devunison/actions/runs/47096040997. Earlier successful all-nine live run and CI https://github.com/rijonrrb/devunison/actions/runs/47090632685 are recorded in research/phase-3/VERIFIED-CHECKPOINT.md.

## Phase 4 local verification — 2026-12-03
Code b9edc02 (UI correction after e0a13a0): 60 Rust tests, 5 frontend tests, 15 native smoke checks passed; final UI-only correction rebuilt and smoke retested. 20 independent hardware checks passed; 3 scans; actual native Xcode selection and cached Go release / E-volume interactions verified. Clippy -D warnings, format and TypeScript/build passed. Initial profile serialization nesting and UI locator issues resolved. D3D11 label corrected and retested. Evidence: research/phase-4/local-results.json. Hosted CI pending https://github.com/rijonrrb/devunison/actions/runs/47127088819.

## Phase 4 final review
63 Rust, 5 frontend, 15 native smoke passed, clippy and build passed. WSL CLI/kernel and D3D12 live query verified. Original CI passed and main merged. New hardening CI pending.

## Phase 5 final local regression
82 Rust tests: 28 catalog + 22 core + 19 dependency + 5 platform + 8 storage. 5 frontend, 20 native smoke checks passed; strict Clippy, TypeScript, native build passed. 19 dependency tests include malformed/duplicate manifests, DTD, YAML depth, oversized files, hardlinks, stale root lock, runtime pin conflict, architecture mismatch, ambiguity, Node/Composer/Python/Rust/Go/Dart/.NET/Maven/Gradle/Bun/Ruby fixtures. Actual native picker selected E:/DevUnison, requirement table and wizard plan rendered. Initial UIA controls generic Pane; exact DevUnison-owned Win32 dialog control QA succeeded. Final CLI aggregate in research/phase-5/local-scan-summary.json. Initial hosted CI passed; expanded hosted CI pending.

## Phase 5 runtime and native resolution verification
91 Rust tests (63 prior + 28 dependency), 5 frontend, 23 native smoke passed; strict Clippy and builds passed. Node, PHP clean/configured, Python and Rust version probes succeeded. .NET --version nonzero, no SDK in --list-sdks. Native npm QA: valid/stale/manager pin/workspace/workspace stale + Node probe 6/6 expected; original fixture hashes unchanged. Owned Composer/pip/npm manager QA 8/8 expected outcomes. Native Cargo metadata 352 resolved nodes and unchanged lock. Real desktop cancellation, approval and installed evidence all passed. Final code 060f46d hosted CI pending.

## Phase 5 walkthrough feedback regression
Catalog tests 36, dependency tests 31, core 22, platform 5, storage 8 = 102 Rust tests passed; 7 frontend tests, strict Clippy, formatting and TypeScript passed. Native Node/npm QA 6 expected outcomes and unchanged fixture hashes; fixed script final exit status after expected negative case. Website export contract passed (156 entries, 110 providers). Initial live source QA 91 fresh and 19 rate-limited; Flutter Windows x64 official header-only QA returned Content-Length 1869410092 bytes, no payload downloaded. Previous hosted CI failure fixed in workflow; latest native desktop/smoke and hosted verification recorded separately.

Final checkpoint: implementation 258a869 pushed; native Windows desktop build and WebView smoke passed, website export contract passed. Hosted run 47179979723 in progress at checkpoint. Old preview did not gracefully terminate; it was not force-killed. Updated executable built successfully nonetheless. Phase 5 remains open.

Final local regression: 109 Rust tests (38 dependency, 36 catalog, 22 core, 5 platform, 8 storage), 7 frontend tests, 18 native fixture cases (6 npm, 5 Composer, 7 pip), 23 Windows smoke checks; formatting, strict workspace Clippy, TypeScript, desktop build and diff check passed. The new adapter dialogs compile and are permission-scoped; actual Composer/Python dialog approval paths have not yet been manually exercised end-to-end. Current hosted CI required after code push. Phase 5 remains open; Phase 6 not started.

## Daily metadata discovery checkpoint (2026-12-04)
See research/phase-5/DAILY-METADATA-DISCOVERY.md. All 46 previously unmapped catalog entries plus 11 fallback/reference entries have explicit source or scope mappings. 139 daily check keys; 33 fresh supplemental observations, 10 stale related snapshots, 13 reference-only and 1 unavailable. SQLite daily claims, opt-in desktop worker, website daily export and source labeling implemented; no unverified installers, no OS scheduler. Local 112 Rust, 7 frontend, 25 Windows smoke checks and export contract passed. Phase 5 remains open; Phase 6 not started.

## Exact graph and native pnpm checkpoint (2026-12-04)
See research/phase-5/EXACT-GRAPH-AND-PNPM.md. Cargo exact lock identity (version/source), NuGet target framework scope and pnpm v9 peer snapshot references improved. Real DevUnison Cargo comparison: 524 lock rows, 1,637 exact lock edges; 933/933 native Windows x64 package-version pair edges present, Cargo.lock unchanged. Scoped pnpm v10 single-importer native frozen lock-only adapter and 9/9 synthetic fixtures verified. Final 116 Rust, 7 frontend, 25 smoke checks, strict lint/build passed. Previous 710653f Windows CI passed. Phase 5 remains open; Phase 6 not started.

## Windows local acceptance checkpoint (2026-12-04)
Owner prioritizes Windows local development; production hosting/signing and macOS/ARM64 testing deferred without removing roadmap requirements. See research/phase-5/WINDOWS-LOCAL-ACCEPTANCE.md. Beginner required-software verification actions, Composer/Python UI wiring and separate npm/Composer transitive lock/installed metadata evidence implemented. Scan optimization verified on DevUnison and an owner local Laravel project; 117 Rust, 8 frontend, 27 smoke, 9 pnpm fixture reruns passed. Previous 3e6c874 hosted CI passed. Local development build usable for tested scopes; universal native adapter gates remain open, Phase 6 not started.

## Windows-only local scope and native adapter checkpoint (2026-12-04)
Owner explicitly excludes macOS, production-only release hardening and deployment from current completion scoring. These gates remain in the roadmap but do not block local completion. Native Yarn v4, Go module graph (checksum-matched cached metadata) and Bun v1 text lock scoped checks implemented with desktop UI, native confirmation and isolated snapshots; 25/25 native fixtures, 120 Rust, 11 frontend and 27 smoke passed. See research/phase-5/WINDOWS-NATIVE-YARN-GO-BUN.md for remaining Windows-local blockers. Phase 5 remains open solely due to remaining local scope; Phase 6 not started.
