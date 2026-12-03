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
