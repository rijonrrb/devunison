# Phase 3 verified local checkpoint — 2026-12-03
Code: 12ec3dd (catalog), 3136675891dda5a2d61846e2c76f8ab85dd454d7 (patched cryptography). Final hosted Windows CI run: https://github.com/rijonrrb/devunison/actions/runs/47090632685, pending at time of checkpoint. Do not merge main or mark all phase gates passed until this exact code run succeeds.

## Implementation
Portable crates/catalog with strict typed schema v1 and 156 catalog entries (20 languages, 54 frameworks, 7 libraries, other tools/services); 9 provider adapters. Catalog-only is not managed support. Stable/LTS/preview/beta/RC/alpha/dev, version and OS/architecture filters, optional release dates, EOL, notes, URLs, size, checksum and signature references. Unknown values not fabricated. Local SQLite validated last-good cache, 6h TTL, 60s manual cooldown, 5min failure cooldown, 1h rate-limit backoff; stale/unavailable/empty state; offline-only reads and selected-provider timed refresh. Fixed allowlisted HTTPS destinations, no redirects, bounded body, TLS validation, no remote commands. Typed IPC, per-provider locks, blocking network work off UI thread. Ed25519 strict verification primitive tested; no production trust key, unsigned remote executable recipes or deployed website. Shared website JSON export and local static preview using same Rust engine. No runtime installation.

## Final live metadata results (before crypto-only upgrade; no provider logic changed afterward)
| Provider | Records | Asset refs | Scope |
|---|---:|---:|---|
| Node | 886 | 2348 | nodejs.org/dist/index.json and upstream Release schedule, returned history |
| Go | 371 | 3013 | go.dev/dl JSON returned history; legacy missing hashes unknown |
| Flutter | 751 | 1769 | official Windows and macOS release feeds merged |
| Composer | 100 | 103 | getcomposer.org/versions + first 100 upstream GitHub releases |
| .NET SDK | 605 | 5208 | official index and all returned channel files |
| Temurin JDK | 87 | 174 | latest feature and LTS majors, 20 GA records per major, Windows x64 |
| Python | 482 | 2564 | python.org release and release_file API join |
| PHP | 203 | 32 | official major releases, 100 history records each PHP7/8 and current Windows TS/NTS archives |
| Rust | 2 | 8 | official current stable/beta manifests |
Total 3,487 normalized release rows, 15,219 asset references, 9/9 live providers. Asset references are not verified or downloaded binaries. Metadata coverage varies. Rust nightly/history, JDK EA/other arch, historical PHP Windows binaries and exhaustive Composer/JDK history remain future expansion. Missing fields displayed unknown. PHP canonical Windows feed https://downloads.php.net/~windows/releases/releases.json. Node latest stable and LTS v26.14.0 in observed feed, alpha excluded. Counts are snapshots, not permanent claims.

## Tests
Final local Windows after patched dependency: 24 catalog + 13 foundation Rust tests = 37 passed, 5 frontend model tests, 9 native smoke checks passed (dashboard, theme, invalid theme, restricted and unknown IPC, catalog loaded/rendered, offline empty cache, invalid provider denied). Clippy -D warnings, rustfmt, TypeScript, Prettier, Vite build and native debug executable passed. Website export contract exact seed/revision equality and provider identities passed; loopback HTTP 200 for all five site files, offline re-export preserved 9 snapshots. Actual native UIAutomation test: catalog navigation, search Node.js, selection, cached latest stable v26.14.0 visible; screenshot local .dev-cache/phase3-catalog.png. No screenshot published. No macOS execution, install, publisher binary signature verification, full audit or production website deployment.

## Resolved issues
Initial SQLite u64 conversion compile failure; Rust optional TOML field panic; Go legacy empty digest; Flutter +hotfix file name; .NET historical blank RID and official Microsoft host; PHP official redirect (canonical endpoint instead of following unrestricted redirects); initial WebView smoke timed out because payload fields were missing, fixed and retested. OSV initially flagged curve25519-dalek 4.1.3 (RUSTSEC-2026-0620 AVX512 issue; stable compiler was not affected in that configuration). Upgraded ed25519-dalek 3.0.0 / curve25519-dalek 5.1.0, re-tested signature, workspace and native smoke. Final OSV scan 494 registry entries, 4 records on chrono/glib/proc-macro-error, all absent from Windows x64 dependency tree; glib records alias. Not an advisory-free all-platform lockfile. Direct license metadata reqwest/semver/toml MIT OR Apache-2.0, ed25519-dalek BSD-3-Clause, rusqlite MIT; full transitive SBOM later.

## Reproduce / limitations
Use project-local .dev-cache and existing stable Rust, no global settings. cargo run --locked -p devunison-catalog --bin catalog-export -- .dev-cache/catalog-live --live; rerun without --live for offline export; node tests/website-contract.mjs .dev-cache/catalog-live; scripts/build-catalog-site.ps1 -Live for local static preview. Website deployment, scheduled production publication and key provisioning later; conditional ETag transport not implemented (TTL/backoff implemented). No all-platform support or all historical versions claim. Desktop Commander stopped responding after successful local build/visual QA, so final local docs/sync needs verification when connection returns. Two local draft docs CATALOG-PROVIDER-CONTRACT.md and PHASE-3-ACCEPTANCE.md were written but not yet committed at this checkpoint. Main remains Phase 2 until verified CI gate and closure. No unattended agent work implied.
