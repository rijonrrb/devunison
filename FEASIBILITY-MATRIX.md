# Feasibility matrix — preliminary 2026-12-03
One row = one capability group, not each individual UI action. F=documented feasible design (not implemented); C=conditional on permission/provider/OS; P=prototype or evidence required; R=platform-restricted; N=not feasible as stated; D=deferred beyond MVP. W/M refer to Windows/macOS; all architectures need asset checks. Sources in RESEARCH-REPORT.md; catalog entries not tested. Every row requires acceptance tests before verified status.

| ID | Capability | Class | W / M | Prerequisite, risk, test | Phase |
|---|---|---|---|---|---|
| F01 | Rust/Tauri GUI, local SQLite | F | both | build toolchain, webview, CI smoke | 2 |
| F02 | Typed IPC and least privilege | F | both | capability scopes; reject invalid commands | 2 |
| F03 | Technology selection and setup plan | F | both | schema and fixture validation | 3–5 |
| F04 | Live Node version discovery | F | both | upstream index; cache/asset filtering | 3 |
| F05 | All other provider release feeds | P | varies | per-feed schema, rate limits, signatures | 3 |
| F06 | Website shared metadata/offline cache | F | both | signed schema snapshots, stale indicator | 3 |
| F07 | CPU/RAM/storage/OS detection | P | both | compare against native tools | 4 |
| F08 | GPU/VRAM/CUDA/virtualization/WSL | C | varies | driver permissions; Apple unified memory; unknown allowed | 4 |
| F09 | Official requirements and size estimates | P | both | versioned vendor data, unknown sizes | 4 |
| F10 | Manifest and lockfile analysis | F | both | parse without execution; bounded input | 5 |
| F11 | Native package managers/transitive resolution | C | both | trust, lockfiles, registry, scripts | 5–6 |
| F12 | Download queue/progress/speed/cancel/retry | F | both | HTTP fixture, cancellation | 6 |
| F13 | Resume/restart recovery | C | both | Range/206, validator, checksum | 6 |
| F14 | Integrity and signature verification | C | both | trusted digest/key source; block mismatch | 6 |
| F15 | Portable archive extraction/install | C | both | zip slip, symlinks, file limits, ownership | 6 |
| F16 | EXE/MSI/MSIX/DMG/PKG installs | C | OS-specific | approved privilege, official switches, package license | 6 |
| F17 | Universal silent/custom-path install | N | neither universally | vendor restriction; interactive fallback | 6 |
| F18 | Universal rollback | N | neither universally | only owned artifacts/supported uninstall; journal | 6 |
| F19 | Side-by-side runtime and project env | C | both | tool-specific, no global PATH mutation | 7 |
| F20 | Runtime updates and removal | C | both | consent, active references, owned files | 7 |
| F21 | Import/create/clone/workspaces | F | both | trust, templates, bounded file scan | 8 |
| F22 | Run/build/test/logs/ports/browser | C | both | native command adapters; loopback; process trees | 8 |
| F23 | Automatic env config/migrations | C | both | preview and explicit migration consent | 8 |
| F24 | Native Apache/Nginx/PHP | C | varies | TS/NTS CRT, Windows Nginx limitations | 9 |
| F25 | Native DB/cache service management | P | varies | vendor binaries, licenses, data-dir isolation | 9 |
| F26 | Local domains/TLS/reverse proxy | C | both | DNS/hosts/trust store consent | 9 |
| F27 | XAMPP/Laragon/Wamp/MAMP/Herd integration | P | varies | inspect APIs/configs; preserve external data | 9 |
| F28 | SQL database explorer/edit/query | C | both | drivers, DB role, dialect, cancellation | 10 |
| F29 | SQL Server/MongoDB/Redis specialized UI | P | both | different drivers/dialects/protocols | 10 |
| F30 | Backup/restore/import/export | C | varies | engine versions, permissions; disposable restore | 10 |
| F31 | Neon/Supabase direct PostgreSQL | C | both | TLS, roles, network, pooler limitations | 10 |
| F32 | Neon management API | C | both | scoped key/plan/rate limits; mock/live authorized tests | 10 |
| F33 | Supabase management/storage/auth/functions | C | both | separate tokens/RLS; per-operation permissions | 10 |
| F34 | Secure OS credential store | P | both | keychain/credential vault access; no plaintext fallback | 2/10 |
| F35 | Android SDK/emulator/device integration | C | both | SDK terms, JDK, virtualization, architecture | 11 |
| F36 | Native iOS build on Windows | R | no / yes | Xcode on Mac or authorized remote Mac | 11 |
| F37 | Docker/Podman | C | both | virtualization, licensing, privileged service | 11 |
| F38 | AI/game/embedded and broad ecosystem | D | varies | individual GPU/compiler/SDK/provider gates | 11 |
| F39 | Signing/notarization/updater | C | varies | credentials, platform policies, approval for paid cert | 12 |
| F40 | Universal guaranteed framework compatibility | N | neither | tested support tiers and unknown status | all |
| F41 | Benchmarks/QA/accessible UI | P | both | real OS/arch devices, metrics, fixtures | all |
| F42 | All 50+ frameworks fully managed at initial MVP | D | varies | stage catalog, detect, manage, verify | 3–11 |

Counts: 42 grouped capabilities. No percentage of the complete specification is claimed; this matrix is not a complete atomic requirement inventory. No row is implementation-verified. Classification and detailed hardware/license/API mapping must be expanded in Phase 1.

## Windows-first scope
F01 Tauri Wry builder typecheck passed; full application launch P2. F04/F12–F14/F19/F22/F28 limited research evidence only (TEST-RESULTS.md). F34 Windows vault API documented; actual vault test P2/P10. F36 Windows native iOS restricted; macOS validation deferred. Provider matrix, architecture and closure supplement 42 grouped capabilities. No universal feasibility percentage.
