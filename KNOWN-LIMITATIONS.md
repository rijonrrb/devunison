# Known limitations — Phase 1
- Evidence coverage is not product support. Seven release feeds and small isolated probes are validated on Windows x64 only. macOS catalog retrieval is not a macOS execution test.
- Remote metadata schema/URLs change. Flutter 404 reproduced; Node prerelease sorting observed. Fail closed, retain last validated cache, expose stale/unknown.
- No promise of universal silent installation, custom drive support or rollback; require user approval and provider capability. Never change global PATH automatically.
- Native iOS build requires macOS/Xcode. Flutter documents Intel Mac support being phased out: https://docs.flutter.dev/reference/supported-platforms ; track per-release OS/arch limitations.
- Official PHP Windows binaries/extension ABI and Windows Nginx limitations constrain native service support.
- Read-only UI is not a database permission boundary: enforce engine read-only role or connection mode; arbitrary SQL and cloud operations need authorization.
- No cloud credentials requested, no paid resources created, no real DB integration tested.
- Tauri/WebView2/Xcode build, Rust dependencies, installer signing, Apple notarization, ARM64 and Intel Mac tests remain open. GitHub runners are candidates; check applicable quota/pricing before nonstandard or paid runners.
- Brand/trademark clearance not complete; no stable publication until checked.
- Broad catalog candidates are not managed support. Release-specific tool licenses, binary redistribution rights and hardware requirements remain to be verified.
- The complete project specification is larger than the 42 grouped feasibility rows; no global completion/feasibility percentage claimed.

## Checkpoint 3
Portable Node, PHP/Python fixture and Tauri typecheck pass. Full desktop launch, real installers and framework-specific installation not tested. Windows 10 general support ended 2025-10-14; recommend Windows 11 clean tests. macOS native implementation/build/test/signing deferred; ARM64 unverified. License metadata not legal clearance. Windows-first Phase 1 planning baseline closed; exact provider checks and security/release audits remain delivery gates.

## Phase 2
Windows x64 foundation verified on local host and standard hosted Windows CI, not consumer Windows11/ARM64 or macOS compatibility. Debug build only. Future modules visibly planned. Three advisory-bearing lockfile packages absent from Windows x64 tree; revisit other target graphs. GitHub CI actions v4 runtime deprecation warning is nonblocking; maintenance update later. No production credentials, updater, installer, full hardware or provider functionality.

## Phase 4
Only Windows x64 actual machine verified. Native macOS, ARM64, multi-host benchmarks, DevUnison minimum resource envelope, complete vendor version-by-version requirements, Vulkan/OpenGL/D3D12 capability, WSL runtime/kernel readiness and licensing/OS lifecycle remain unverified. CUDA driver max is not toolkit/model compatibility; individual asset match is not full installation readiness. Generic catalog profiles explicitly unverified. No installation or changes to Windows settings.

## Phase 5 remaining acceptance work
Passive file/SDK metadata is not a verified active runtime; wrappers and aliases can be unresolved. PHP DLL presence does not establish loaded extensions or ABI. Native package-manager dry-run/resolution, complete workspace/peer/marker/target semantics, installed package verification, full dynamic Gradle/Maven/MSBuild/Ruby/CMake models, binary Bun lock, every framework version's recipe, approved probe isolation and broader real-world project coverage remain unverified. Scan bounds and lock graph ambiguity are explicit. macOS/ARM64 native execution deferred. Phase 5 remains open.

## Phase 5 updated limitations
Approved fixed executable probes and scoped native npm v3 dry-runs now implemented and tested. Installed metadata inspection covers Node, Composer and conventional Windows .venv direct declarations; it is not complete installed/transitive runtime selection. Composer/pip/Cargo native manager QA passed only as owner-operated integration fixtures, not app-native adapters. npm native support bounded to registry packages and explicit/simple workspace globs; custom registry/overrides/local/git, complex workspace patterns and unsupported formats require review. No actual installation, full OS sandbox, authenticated publisher trust or universal graph fidelity. .NET host observed with no SDK. Keep expanded Phase 5 acceptance open.

## Walkthrough follow-up
91/110 configured providers responded fresh in initial live QA; 19 rate-limited and 46 entries reference-only. Registry/package/tag metadata is not a binary, install, compatibility or lifecycle guarantee. Next.js latest-only; history bound. Missing LTS/EOL, download sizes and platform requirements remain explicit. Full native manager adapters and complete installed graph remain open. New project wizard generates a plan only; automatic project creation requires Phase 6–8 verified installation and runner infrastructure.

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
