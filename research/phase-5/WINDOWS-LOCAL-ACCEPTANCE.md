# Phase 5 Windows local development acceptance checkpoint — 2026-12-04

## Scope
Owner clarified Windows local development is the immediate target; no current production server/deployment or macOS verification. Preserve cross-platform core and original universal feature requirements. Do not conflate local use of tested planning workflows with universal native manager coverage or production readiness. Phase 5 universal implementation remains open; Phase 6 not started. No system registry/global PATH/startup changes, paid service or global installation in this checkpoint.

## Local UX
- Added runtime verification and supported package-manager checks directly beside required software in beginner overview, with explicit executable choice when multiple candidates exist. Root manifest/lock evidence selects npm/pnpm/Composer and Python metadata actions. Fixed Composer and Python buttons previously missing despite registered backend IPC; also available in advanced tool view.
- Results expose manager and captured metadata fingerprints; host inventory refresh clears stale native evidence. The action-selection model has regression tests and all commands still require the native approval workflow; no arbitrary command execution.
- The desktop application still plans only, not installs or runs projects. Those are Phase 6–8 capabilities.

## Local lock-versus-installed evidence
- Separate read-only evidence table for npm v2/v3 package paths and Composer installed.json; nested versions checked at exact physical node_modules location rather than treating hoisted name as identity. Manifest/lock scan hash rechecked; no execution, no package payload authentication. Optional/platform-dependent npm entries and absent Composer development entries require conditional review rather than unconditional failure.
- Bounded scan: max 1,500 rows, 16 MiB aggregate npm metadata budget (plus separate bounded Composer metadata reads), 12-second observed lock-check budget, partial marker when exceeded or unsupported. No guarantee of wall-clock cancellation during blocked filesystem I/O. Linked/local workspaces and nonconventional package layouts remain unsupported.
- Filesystem scan optimized to skip expensive metadata calls on ordinary non-manifest files; directories/manifests retain no-link validation. Directory/entry limits 256/16,000, 8-second observed traversal budget, depth 3 unchanged. No project source executed.
- Real local scan (aggregate only, no private project paths or content in public repo): DevUnison 84 npm lock observations (37 exact metadata matches, 47 conditional); separate owner local Laravel project 947/947 lock observations, 893 matches, 54 conditional, no reported scan limit, 3,630 ms. Initial pass reached only 622/947 at 5,477 ms; revised budgets and traversal optimization resolved that observed limit. Does not mean 947 package payloads or actual runtime behavior are verified. Both scans read-only.

## Validation
- 117 Rust workspace tests (43 dependencies, 39 catalog, 22 core, 5 platform, 8 storage), 8 frontend tests, 27 Windows WebView smoke checks, strict Clippy, formatting, TypeScript and desktop build all passed. Smoke includes new lock metadata IPC and rejection of three invalid adapter inputs. pnpm native 9/9 rerun after previous reserved-property hardening; original synthetic inputs unchanged.
- Existing 3e6c874 hosted Windows CI 47331650989 succeeded. New CI pending after push. Actual manual yes/no Composer, Python and pnpm dialog paths not exercised end-to-end; no assertion otherwise.
- Debug executable: E:\DevUnison\target\debug\devunison-desktop.exe (development build, not signed release).

## Remaining Windows-local gates
| Ecosystem | Current local support | Remaining |
|---|---|---|
| Node/npm | Static detection, installed/lock evidence, scoped native offline snapshot | General external/complex workspace graph and manual QA |
| pnpm | Exact v9 snapshot, scoped v10 native check | Multi-importer, linked, overrides and other format support |
| PHP/Composer | Static, installed/lock evidence, scoped native lock/platform check | Complex repository/alias/override and full native graph; manual QA |
| Python | Static + conventional venv metadata, scoped native pip check | Full project lock resolution, actual selected interpreter, uv/Poetry |
| Yarn/Bun | Static parsing and planning | Native validation and real local fixtures |
| Rust/Cargo | Exact lock graph, owner-operated real native comparison | In-app native adapter and selected features/targets |
| Go | Static manifest and guidance | Native module graph and installed toolchain test |
| Java/Maven/Gradle | Static manifests/locks and guidance | Native project/SDK evaluation with trust controls |
| .NET/NuGet | Static manifests/framework-scoped lock | SDK/native restore evaluation, actual installed SDK |
| Dart/Ruby/native stacks | Static parsing and guidance | Native adapters and realistic toolchain fixtures |
| Catalog | Primary and supplemental SQLite observations and daily worker | Some sources unavailable/reference-only; full elapsed soak |
| Security | Explicit native approval, immutable project snapshots and process resource bounds | Complete publisher/tree trust, hostile executable tests and genuine OS sandbox remain release risks |

Production hosting, signing, notarization, macOS and Windows ARM64 verification are deferred per Windows local priority, not removed. Local diagnostics still require trustworthy installed tools; no weakened OS security. Installer/download, environment switching, project creation and serving remain later roadmap phases. Source references for remaining native approaches: https://doc.rust-lang.org/cargo/commands/cargo-metadata.html ; https://go.dev/ref/mod ; https://learn.microsoft.com/en-us/dotnet/core/tools/dotnet-package-list . No full Phase 5 completion claim.
