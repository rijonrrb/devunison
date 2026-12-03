# Windows-first implementation gates
Portable core required. Windows adapters first, macOS native work deferred. Version-specific research and exact tests at each gate. Each phase updates docs, relevant lint/tests, security and performance evidence.
| Phase | Scope | Required acceptance evidence |
|---|---|---|
| 2 | Rust workspace, Tauri/React/TS/Tailwind, SQLite migration, typed IPC/errors/logging, UI shell, platform traits/mocks, Windows adapter, CI | fmt/clippy/test, frontend build/typecheck, real Windows desktop launch, SQLite migration, denied undeclared IPC, clean Windows CI |
| 3 | catalog kinds, provider schema, release discovery/cache, website metadata | fixtures/live, stable/LTS filters, stale cache, bad schema rejection, signed/allowlisted metadata |
| 4 | hardware/OS/architecture/driver/storage/virtualization/WSL compatibility | compare native facts, unknown/low disk tests, official vs measured requirements |
| 5 | detect binaries and versions, manifest/lockfile analysis, dependency plan/setup wizard | JS/Python/PHP fixtures, conflicts and malformed manifests, no script execution |
| 6 | queue, retry/resume, cancellation, ETA, checksum/signatures, archive/installer, approval/journal/recovery | verified real downloads, hostile archives, HTTP negatives, failure recovery, portable and vendor installers on disposable Windows VM |
| 7 | multiple versions, pin/switch/update/remove, manager integrations | two versions, no global PATH change, lockfiles preserved, owned removal |
| 8 | create/import/clone, project configuration, run/build/test/logs, ports/browser/stop/restart, monorepos | real trusted Next/React, Laravel, Django/FastAPI samples; process tree shutdown; no silent migration |
| 9 | Apache/Nginx/PHP/DB/cache, external XAMPP/Laragon/Wamp/Herd, local domains/TLS/reverse proxy, backups | isolated ports/config/data; recovery, existing config preservation, permissions/licenses |
| 10 | SQL/NoSQL explorer, CRUD/query/schema/import/export/backup, Neon/Supabase | disposable DB tests, read-only roles, TLS, secrets, transactions/cancel, scoped mocks and authorized live tests |
| 11 | Java/Go/Rust/.NET, mobile/Android, game/AI/DevOps/embedded, Docker/Podman, website | per-provider download/build/run, hardware/license checks, explicit unsupported status; native iOS/mac deferred |
| 12 | security audit, benchmarks, Windows installer/update/signing, docs/SBOM, beta/release | clean Windows 11 and low/mid/high testing, actual package and signatures, audit, no critical unresolved bugs |
No phase completed just by writing code. Stop impacted operation for external permission/license/cost; unrelated safe work may continue. No fake progress or background promises. Windows standard public GitHub CI candidate; paid resources require approval.
