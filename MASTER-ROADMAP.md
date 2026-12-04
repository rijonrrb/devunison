# DevUnison master roadmap — research checkpoint 2026-12-03
Status: Phase 1 Windows-first research/planning complete; Phase 2 ready; no production implementation yet. This supersedes the initial seven-phase outline; retain its history. The 33-section user specification remains authoritative. This document is an implementation-oriented summary, not a replacement for the specification.

## Product
MIT, public, local-first universal developer control center and companion website for Windows and macOS (x64/ARM64, Intel/Apple Silicon). Web/frontend/backend/full-stack, mobile, desktop, AI/data, game, DevOps/cloud and embedded. Catalog-only, detected, managed and verified are distinct support levels. Prefer popular languages but never equate survey use with market share.

## Phase gates
| Phase | Deliverables | Acceptance gate |
|---|---|---|
| 1 Research | Feature inventory, competitor/license review, sources, feasibility and compatibility matrices, MVP definition, threat model, provider prototypes plan | Every requirement traced, release-specific evidence checked, unresolved cases explicitly deferred; no product code before gate |
| 2 Foundation | Rust workspace, Tauri 2, React/TS/Tailwind, SQLite migrations, typed IPC, platform abstractions, basic UI, CI | fmt/clippy/tests; clean Windows and macOS builds; deny-by-default IPC; no global changes |
| 3 Catalog | Typed/versioned metadata, release adapters, stable/LTS/EOL/prerelease, cache, shared website catalog | Fixture/live schema tests, architecture filters, offline/error handling, no remote executable recipes |
| 4 Compatibility | CPU/architecture/RAM/GPU/VRAM/storage/OS/virtualization/WSL checks, requirements and disk estimate | Unknown is explicit, official vs measured requirements separate; tests for low disk/unknown GPU |
| 5 Detection | Runtime discovery, manifest/lockfile parsing, dependency/conflict plan, guided setup | Read-only scan, project trust, multiple managers, no global PATH changes or arbitrary scripts |
| 6 Download/install | Queue/progress/speed/ETA, cancel/retry/resume, integrity and approval, portable & OS installers, verification/recovery | Local mock HTTP tests incl. range/ETag/partial corruption; signed/trusted assets; explicit installation consent; failed install recovery |
| 7 Runtime management | Side-by-side versions, project/session/global defaults, update/pinning/removal, manager integration | Two versions coexist and project A cannot alter B; removal only owned artifacts; global mutation requires consent |
| 8 Projects | Create/import/clone, recent/favorites/workspaces/monorepos, config/env, run/build/test, logs, ports, restart/browser | Trusted sample projects serve on loopback, process tree cleanup, secret redaction, no silent migrations |
| 9 Services | Native Apache/Nginx/PHP/DB/cache, configuration, health, local domains/TLS/reverse proxy, integration with existing stacks | Isolated data dirs/ports, stop only owned processes, external config preservation, backups restored in disposable fixtures |
| 10 Databases | SQLite/MySQL/MariaDB/Postgres; then SQL Server/MongoDB/Redis; schema/data editor, query, transactions, cancel, import/export/backup; Neon/Supabase | Read-only DB roles tested; pagination/parameterization/identifier escaping; TLS; secrets never logged; cloud API scopes and destructive confirmation |
| 11 Expansion | Mobile/desktop/AI/game/DevOps/embedded, Docker/Podman, wider catalog, website downloads/docs/catalog/FAQ/security | Platform-specific smoke tests; explicitly mark unverified entries; website metadata signed, no credentials, offline desktop |
| 12 Release | Security audit, benchmarks, packaging/updater, signing/notarization, beta/stable docs | CI on supported OS/arch, independent real device checks, SBOM/third-party notices, signed release, reproducible acceptance evidence |

Security, documentation, testing and accessibility apply at every phase. No phase is complete on code alone. For each phase create detailed objective/scope/dependencies/tasks/tests/performance/security/deliverables/remaining issues in phase tickets before implementation. Keep main stable; small commits and topic branches, no force push.

## MVP decision (proposed, not user scope reduction)
First private development milestone: Windows x64 and macOS Apple Silicon verified first, other architectures tracked. JS/TS (Node/npm, React/Vite, Next.js, Express/Nest), Python (uv/venv, Django/FastAPI), PHP (Composer, Laravel) vertical slices; Java/Spring, Go, Rust, .NET and mobile follow in the same roadmap. Start with existing runtime detection then controlled side-by-side portable installs where verified. Run a trusted sample project end-to-end. SQLite/Postgres/MySQL read-only browsing after runner milestone. Do not advertise all 20 languages or 50 frameworks as managed at MVP. No mandatory cloud account. No paid service without consent.

## UI
Dashboard, projects, catalog, setup, dependencies, runtimes, downloads, installs, services, databases, cloud, compatibility, logs, settings, updates. Global search, progress, empty/error states, toasts, confirmations, shortcuts, dark/light, accessible keyboard navigation, configurable paths, tray if useful. Website: intro, catalog, downloads, requirements, guides, release notes, GitHub, contribution, FAQ, security/privacy and issue reporting.

## Operating rules
E:\DevUnison on owner PC; no unrelated projects, registry, global PATH, system config, antivirus changes, paid services, sensitive credentials, destructive changes or production deployment without approval. Other users choose their own locations. No claims of unattended activity or unverified support. Record checkpoints and blockers.

## 2026-12-03 Windows-first amendment (supersedes conflicting earlier gates)
Phase 1 Windows-first research/planning baseline COMPLETE, see PHASE-1-CLOSURE.md. Windows x64 primary, Windows 11 recommended release target, Windows 10 legacy compatibility observed, ARM64 separately gated. macOS native implementation/build/test/signing deferred at owner direction; portable shared core and adapter contract mandatory. Earlier macOS milestone and both-platform Phase 2 test requirement deferred. P12 Windows release only unless macOS work is resumed. Per-provider exact release/asset/license research and integration tests are mandatory at feature delivery gates; no feature removed from long-term scope. PHASE-EXECUTION-PLAN.md gives updated gates.

## Phase 2 closure — 2026-12-03
Windows-first foundation completed and verified locally plus hosted CI at code commit 8b0df34. See PHASE-2-ACCEPTANCE.md. Phase 3 next; macOS native work deferred. All subsequent feature gates remain mandatory.

## Phase 4 local acceptance — 2026-12-03
Windows-first hardware compatibility engine implemented and locally verified. Final CI/integration gate remains; see PHASE-4-ACCEPTANCE.md. Phase 5 dependency planning next after integration. Full requirement/provider support expands with later version-specific gates; macOS native work deferred.

## Phase 5 implementation checkpoint
Windows-first static inventory, manifest/lock evidence and wizard baseline implemented/tested. Do not mark full Phase 5 complete: native resolver and active-runtime/extension validation, workspace/conditional graph fidelity and wider real-world testing remain open. See PHASE-5-ACCEPTANCE.md and research/phase-5/RESEARCH.md.

## Phase 5 walkthrough UX acceptance additions
Beginner existing-project overview, framework-specific setup planning, explicit source coverage and missing metadata, and eventual one-click approved official starter creation are mandatory. See research/phase-5/UX-AND-CATALOG-REVIEW.md. Project creation/installation remains gated by Phase 6–8; do not close Phase 5 before reviewing outstanding native adapters and provider verification.

## Native adapter and containment checkpoint (2026-12-04)
See research/phase-5/NATIVE-ADAPTERS-CONTAINMENT.md and catalog-live-retry.json. Native bounded Composer validate/platform adapter and native pip installed metadata checks are implemented; 5/5 and 7/7 synthetic native fixture results respectively. Creation-time Windows job containment, explicit inherited handle list, resource budgets and scoped scratch admission checks added; not a complete OS sandbox. Cumulative catalog response evidence 99/110 configured, 11 unavailable, 46 reference-only. Previous 258a869 hosted CI succeeded. Phase 5 remains OPEN for all remaining native manager, full graph, production trust/isolation and real-world gates. Phase 6 not started.

## Daily metadata discovery checkpoint (2026-12-04)
See research/phase-5/DAILY-METADATA-DISCOVERY.md. All 46 previously unmapped catalog entries plus 11 fallback/reference entries have explicit source or scope mappings. 139 daily check keys; 33 fresh supplemental observations, 10 stale related snapshots, 13 reference-only and 1 unavailable. SQLite daily claims, opt-in desktop worker, website daily export and source labeling implemented; no unverified installers, no OS scheduler. Local 112 Rust, 7 frontend, 25 Windows smoke checks and export contract passed. Phase 5 remains open; Phase 6 not started.

## Exact graph and native pnpm checkpoint (2026-12-04)
See research/phase-5/EXACT-GRAPH-AND-PNPM.md. Cargo exact lock identity (version/source), NuGet target framework scope and pnpm v9 peer snapshot references improved. Real DevUnison Cargo comparison: 524 lock rows, 1,637 exact lock edges; 933/933 native Windows x64 package-version pair edges present, Cargo.lock unchanged. Scoped pnpm v10 single-importer native frozen lock-only adapter and 9/9 synthetic fixtures verified. Final 116 Rust, 7 frontend, 25 smoke checks, strict lint/build passed. Previous 710653f Windows CI passed. Phase 5 remains open; Phase 6 not started.

## Windows local acceptance checkpoint (2026-12-04)
Owner prioritizes Windows local development; production hosting/signing and macOS/ARM64 testing deferred without removing roadmap requirements. See research/phase-5/WINDOWS-LOCAL-ACCEPTANCE.md. Beginner required-software verification actions, Composer/Python UI wiring and separate npm/Composer transitive lock/installed metadata evidence implemented. Scan optimization verified on DevUnison and an owner local Laravel project; 117 Rust, 8 frontend, 27 smoke, 9 pnpm fixture reruns passed. Previous 3e6c874 hosted CI passed. Local development build usable for tested scopes; universal native adapter gates remain open, Phase 6 not started.

## Windows-only local scope and native adapter checkpoint (2026-12-04)
Owner explicitly excludes macOS, production-only release hardening and deployment from current completion scoring. These gates remain in the roadmap but do not block local completion. Native Yarn v4, Go module graph (checksum-matched cached metadata) and Bun v1 text lock scoped checks implemented with desktop UI, native confirmation and isolated snapshots; 25/25 native fixtures, 120 Rust, 11 frontend and 27 smoke passed. See research/phase-5/WINDOWS-NATIVE-YARN-GO-BUN.md for remaining Windows-local blockers. Phase 5 remains open solely due to remaining local scope; Phase 6 not started.
