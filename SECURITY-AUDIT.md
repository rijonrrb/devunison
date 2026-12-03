# Preliminary threat review — NOT a completed audit
Current repository contains docs and non-product probes only. No production source, installer, signed artifact or live database integration exists. Audit status: open.

| Trust boundary | Failure mode | Required control and test |
|---|---|---|
| Metadata -> local executable | poisoned URL/redirect, malicious remote recipe | signed versioned metadata and fixed reviewed strategy IDs, HTTPS allowlists, redirect validation; reject unsigned recipe |
| Archive -> filesystem | traversal, junction/symlink escape, decompression bomb | safe extraction with path/size/entry limits, no traversal; adversarial fixtures |
| Download -> install | stale checksum or wrong partial append | independent provenance/checksum/signature, exact Content-Range/validator checks; negative cases |
| Imported project -> command | untrusted lifecycle scripts, shell injection | inspect only on import, explicit trust and argument arrays, narrow IPC; separate script permission |
| Application -> system | privilege escalation/PATH/registry changes | scoped approved installer, log redaction, no default elevation |
| Application -> processes | killing unrelated process, exposing ports | owned process IDs/handles and tree cleanup, loopback default |
| Credentials -> DB/API | plaintext leakage or overprivileged token | native vault, references only, TLS, redaction, test read-only roles, scoped permissions |
| Database edit -> data | unintended destructive changes | transactional preview where feasible, explicit confirmation, disposable tests and verified backups |
| Release pipeline | compromised action/dependency | pinned reviewed actions, minimal permissions, lockfiles, SBOM/license/secret scan, signed artifacts |

Observed evidence: basic local checksum, resume validator, child env, owned child stop and SQLite read-only probes pass. These controls are not yet implemented in Rust/Tauri. No penetration testing completed.

## Additional evidence
Portable Node hash matched and localhost process stopped; PHP/Python fixtures/venv and Tauri builder check pass. No detached publisher signature, hostile input, privilege boundary or process-tree audit completed. Phase 1 design baseline closed, actual security audit open.

## Phase 2 implemented controls
AppManifest lists custom commands explicitly; main-local capability grants only dashboard, set_theme, smoke report. Registered restricted probe and unknown invoke rejected in native WebView smoke. CSP local assets, no privileged remote origins or shell/network/filesystem plugins. Strict theme enum, parameterized SQLite settings and bounded fixed-message events. Smoke mode debug-only and fixed file under local data dir; no arbitrary path in IPC. npm production audit 0 known vulnerabilities at test time. Rust transitive audit, signed release, privilege, process tree, credential and provider tests later. Not a full audit.
Sources: https://v2.tauri.app/security/capabilities/ ; https://v2.tauri.app/security/permissions/ .

## Phase 2 final dependency review
Full npm audit 0 known vulnerabilities. OSV 442 registry lock entries, four advisory records on three packages (glib alias pair, chrono/proc-macro-error maintenance); all three exact versions absent from current Windows x64 cargo tree. Do not claim all target lockfiles advisory-free. Recheck before other platforms/release. Direct pinned licenses checked; full SBOM and notices later. See research/phase-2/dependency-review.md. Phase 2 security gate limited to foundation; actual full audit open.

## Phase 4 targeted review
Read-only hardware scan, fixed system executable paths and no profile, process-local module path, bounded stdout/time, no arbitrary command/path from IPC. Typed provider/channel, bounded version/space, volume must be enumerated. No secrets or hardware inventory uploaded or persisted publicly. 494 registry packages rechecked via OSV; package versions/checksums unchanged; four records on three packages absent from Windows x64 dependency graph. npm audit zero known vulnerabilities. Full release audit and other platform graphs remain open. See research/phase-4/RESEARCH.md and local-results.json.

## Phase 5 scoped review
OSV 518 registry entries, 24 new, 0 removed, prior checksums unchanged. Four advisory records in existing chrono/glib/proc-macro-error packages absent from Windows x64 tree. npm audit zero known vulnerabilities. Static scanning only; root selected through native folder dialog, bounded local fixed-drive reads, reparse/hardlink and resolved-handle checks, strict JSON/YAML/XML limits, URL/complex spec redaction, no project scripts/configs or executable invocation. No direct filesystem or dialog plugin commands granted to frontend. Native resolver sandbox/approved binary trust and comprehensive production security audit remain open.

## Phase 5 approved diagnostics review
Native approval for candidate from bounded inventory, explicit path and SHA-256, Windows file sharing guard, fixed tool-specific argv, cleaned environment, app-owned scratch and bounded output/time with Job Object limits. PHP configured mode explicitly loads trusted installed extensions. npm resolver validates only sanitized source-hash-bound lock snapshot, offline/scripts disabled; rejects unsafe links, unsupported sources and unknown workspace patterns. Real cancellation and invalid IPC verified. NOT a hostile-code sandbox: job attaches after spawn, executable fingerprint is not Authenticode or entire dependency-tree verification, user must trust full installation. OS isolation, pre-start containment, scratch quota/cleanup, supply-chain verification and broader hostile native code tests remain release gates.
