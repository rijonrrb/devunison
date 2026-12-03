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
