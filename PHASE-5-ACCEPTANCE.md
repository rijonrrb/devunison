# Phase 5 — dependency detection and planning
Status: Windows-first read-only implementation locally verified; final integration and native resolver validation remain open.
| Gate | Evidence |
|---|---|
| System tool discovery | Bounded local PATH and known SDK directories; PE architecture/product metadata; SDK manifests; wrappers never executed; PHP extension DLLs are not loaded-extension evidence. |
| Project selection | Native folder picker tested on actual Windows application, DevUnison project selected. |
| Static analysis | JSON, TOML, budgeted YAML, XML without DTD, selected text formats. File hashes, root/child modules, direct/dev/optional/peer/build/indirect declarations. |
| Lock inventory | npm, Composer, Cargo, uv/Poetry, pnpm, Yarn, Dart, NuGet, Bun text, Gradle and Gemfile locks; bounded declared adjacency, unique candidate/ambiguous/unresolved edges, not native resolved graph. |
| Planning | Native-manager preview, manager/pin/lock disagreement and architecture review, conditional/unverified states, no project mutation or command execution. |
| Setup wizard | 31 scoped targets, cached official runtime release selection, reference hardware profile and selected volume, read-only plan. |
| Tests | 19 dependency tests; full regression passed 82 Rust tests, 5 frontend and 20 native checks; exact final results recorded in TEST-RESULTS.md. Initial commit e6acbb8 hosted CI passed, final hardening CI separate. |
| Real UI | Native folder dialog, actual repository selection, requirement view and wizard plan generation passed on initial desktop build. Initial UIA locator did not expose Win32 edit controls; exact app-owned controls verified. |
| Security | No arbitrary path IPC; user folder dialog, fixed manifest allowlist, local fixed drive, reject links/hardlinks, bounded reads, XML entity rejection and YAML budgets; no raw configs or URLs exposed. |
## Open acceptance gates
No native manager resolution executed, no actual runtime executable version/active PHP extension verification, no full workspace inheritance/marker/peer/platform resolution, no native resolver integration tests with isolated disposable installs, incomplete binary Bun lock and other dynamic ecosystem support. Full installed package inventory, complete graph fidelity and every framework version recipe are not established. Native service registration is not service identity or availability. macOS/ARM64 testing deferred. Keep Phase 5 open for these gates; do not claim production-ready or start Phase 6 without reviewing closure.
