# Phase 5 verification evidence — Windows development host
Code: 060f46dc91302618d6802aaecbc99e31186cc994. Prior hardening hosted run 47138527748 succeeded. New hosted run pending at local report time.
## Local exact evidence
- 91 Rust tests, including 28 dependency-specific; 5 frontend tests; 23 native WebView smoke checks. Format, strict Clippy, TypeScript and native desktop build passed.
- Node 26.13.0; npm 11.20.0; Python 3.15.2; PHP 8.4.27 (27 clean / 48 configured recognized loaded extension names; 25 / 46 version records); Rust 1.100.0. .NET version nonzero; list-sdks count zero.
- Native npm snapshot actual repository: dry-run passed 1867 ms CLI, 2080 ms desktop; 2-workspace valid dry-run 1773 ms, intentionally stale peer case native review 1813 ms. npm manager mismatch prevented dry-run. No original files modified; no node_modules created in fixture directories.
- Actual scan: 11 manifests, 81 declarations, 1041 locked records, 3062 edges, 11 observed matching direct installed metadata records, 214 ms scan and 352 ms discovery, no truncation. Single host, not a universal performance claim.
- Native Cargo metadata --locked --offline --filter-platform x86_64-pc-windows-msvc: 352 packages/nodes, lock unchanged.
- Eight disposable manager QA results: npm workspace lock and dry-run success, peer warning plus offline cache miss rejection; Composer lock generation and platform validation success, impossible root manifest/lock platform rejected; pip wheel-only offline dependency selected 1.2.0, impossible requirement rejected.
- Real native UI: folder select, cancel approval, successful approved Node probe, npm native validation and installed metadata table passed; screenshots stored locally (not committed).
## Fixes found during verification
Native npm initially returned nonzero due to the same empty config being loaded as user and global config. Separate scratch config files fixed it. Bundled dependency fields preserved for actual DevUnison lock. Composer negative fixture initially only changed lock; Composer uses root manifest requirement, so both disposable files adjusted and rejection verified. Windows UI Automation initially failed to locate the approved dialog button; test now checks exact spawned-process ownership and uses the dialog's actual control. .NET launcher not equivalent to SDK.
## Source semantics and reproducibility
- npm ci and dry-run: https://docs.npmjs.com/cli/v11/commands/npm-ci ; workspaces: https://docs.npmjs.com/cli/v11/using-npm/workspaces ; package-lock: https://docs.npmjs.com/cli/v11/configuring-npm/package-lock-json
- Composer: https://getcomposer.org/doc/03-cli.md#check-platform-reqs ; Python pip dry-run and --report: https://pip.pypa.io/en/stable/cli/pip_install/
- PHP CLI: https://www.php.net/manual/en/features.commandline.options.php ; Python isolated mode: https://docs.python.org/3/using/cmdline.html ; Windows job objects: https://learn.microsoft.com/windows/win32/procthread/job-objects ; Cargo metadata: https://doc.rust-lang.org/cargo/commands/cargo-metadata.html
- Run scripts/phase5-npm-qa.ps1 with explicit trusted Node path after cargo build --locked -p devunison-dependencies --bin dependency-probe --bin dependency-resolve. Optional scripts/phase5-manager-qa.ps1 uses owner-created fixtures only and trusted paths. No project scripts or installs. See PHASE-5-ACCEPTANCE.md for remaining gates.
