# Platform compatibility — initial checkpoint
All entries are design candidates, none tested. Architecture-specific assets must be verified per release. W=x64 Windows / ARM64 Windows; M=Intel macOS / Apple Silicon.

| Ecosystem | Candidate approach | W | M | Notes |
|---|---|---|---|---|
| Node/npm | official portable ZIP/tar, native npm | candidate/asset check | candidate/asset check | use release index; pnpm/Yarn/Bun separate |
| Python | official installer or uv managed Python | candidate/asset check | candidate/asset check | isolated venv, wheel ABI |
| PHP/Composer | official Windows PHP; macOS provider such as Homebrew | x64 candidate/ARM restricted | provider test/ provider test | CRT, TS/NTS, extension ABI |
| Java | vendor JDK binaries | asset check | asset check | vendor terms; Maven/Gradle wrapper |
| Go | official Go distribution | asset check | asset check | module caches; go toolchain selection |
| Rust | rustup | toolchain check | toolchain check | MSVC/Xcode linker prerequisites |
| .NET | official SDK | asset check | asset check | target workloads differ |
| C/C++ | MSVC/LLVM / Clang | toolchain check | Xcode/LLVM | install consent, compiler ABI |
| Flutter/React Native | official SDKs + Android tooling | Android candidate | Android+iOS candidate | Xcode required for iOS; Android emulator requirements |
| Local servers | own isolated service processes | Windows binaries vary | macOS packages vary | no native PHP-FPM assumption on Windows |
| Docker/Podman | existing provider integration | WSL/VM conditions | VM conditions | license and hardware checks |
| DB clients | native Rust drivers; separate SQL/NoSQL adapters | candidate | candidate | test TLS, auth, dialect and cancellation |
| Windows ARM64 and macOS Intel | no universal promise | per-provider | per-provider | CI architecture coverage and real hardware pending |

No minimum OS version, RAM, disk or benchmark target claimed until official per-version evidence and measured tests. Native vs emulated runtime must be displayed.

## Owner amendment
Windows-first: observed Windows 10 22H2 x64 probes, Windows 11 recommended production target pending clean CI/VM; Microsoft lifecycle separate from technical compatibility. Windows ARM64 unverified. macOS native adapters/build/test/signing deferred, shared contracts retained. See WINDOWS-PROVIDER-MATRIX. No provider full support claim.

## Phase 4 verified Windows baseline
Hardware inventory and four-state assessment implemented. See PHASE-4-ACCEPTANCE.md, catalog/requirements-v1.json and research/phase-4/RESEARCH.md. 19 reviewed scoped profiles plus 156 catalog-only fallback entries. Native OS/architecture and individual cached release download size gates. Exact workload/OS servicing/GPU API, runtime presence and installer support remain separate. macOS native validation deferred.
