# Roadmap
See MASTER-ROADMAP.md, PHASE-EXECUTION-PLAN.md and PHASE-1-CLOSURE.md.
- [x] Phase 1 Windows-first research and planning baseline
- [x] Phase 2 core architecture and foundation
- [x] Phase 3 Windows-first technology catalog and release discovery baseline
- [x] Phase 4 Windows-first system compatibility baseline (original verified and merged; final-review hardening CI passed; integrated main 05284d1)
- [ ] Phase 5 dependency detection and planning
- [ ] Phase 6 download and installation
- [ ] Phase 7 runtime management
- [ ] Phase 8 projects and runner
- [ ] Phase 9 local services and integrations
- [ ] Phase 10 databases and cloud
- [ ] Phase 11 advanced ecosystems and website
- [ ] Phase 12 security, performance, packaging and Windows release
macOS native work deferred; core portable. Provider-specific validation remains mandatory before feature support.

Phase 5 read-only baseline locally verified; native resolution and active runtime validation still open. Do not move to Phase 6 until the open acceptance gates are reviewed.

Phase 5 verification follow-up: approved diagnostics, installed evidence and scoped native npm resolution locally verified. Expanded cross-ecosystem native resolver and production trust gates open; do not start Phase 6.

Phase 5 walkthrough feedback: see research/phase-5/UX-AND-CATALOG-REVIEW.md. New project UX selects individual framework/runtime/starter, verifies requirements, approves destination/download/install, then scaffolds and runs via Phase 6–8 capabilities. Phase 5 remains open for complete native dependency adapters and production trust gates; no main merge yet.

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
