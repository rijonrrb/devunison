# Phase 4 — Windows-first system compatibility checker
Date: 2026-12-03. Status: implementation and local acceptance passed; original hosted Windows CI passed; merged by PR #1 at 71a028d. Final-review hardening locally verified; its hosted CI passed and integrated into main 05284d1.
| Gate | Evidence |
|---|---|
| Hardware and OS inventory | PASS: CPU model/native architecture/core/thread counts, physically installed and OS-visible/free RAM, fixed volumes, caller-available space, OS build/edition, hypervisor/WSL/VMP |
| GPU capabilities | PASS: DXGI dedicated/shared bytes, driver metadata, query-only D3D11 feature level, optional system-directory NVIDIA SMI driver/CUDA max/compute capability. Missing data unknown. No GPU memory summing. |
| Reviewed requirement profiles | PASS: 19 scoped profiles, 156 catalog-only fallback selections. Minimum/recommended/advisory/manual distinctions, source URLs, review dates; no blanket tool support. |
| Compatibility evaluation | PASS: four statuses, Windows build/architecture, RAM, selected-volume capacity, user-supplied extra MiB, virtualization masks, GPU capacity, manual checks and alternatives. |
| Release asset compatibility | PASS: cache-only provider/version/channel lookup, native platform/architecture matching and known individual download size; missing metadata unknown. |
| Regression | PASS: 60 Rust unit tests (28 catalog, 20 core, 4 platform, 8 storage), 5 frontend tests, 15 native smoke checks; fmt/clippy/typecheck/build. |
| Real Windows inventory comparison | PASS 20/20 checks, three scans 3241/2942/2978 ms; two GPUs, two D3D11 levels, five fixed volumes, zero warnings. |
| Real Windows UI | PASS: navigation, native profile selection (Xcode -> incompatible), cached release result. Initial accessibility locator failed because text was split into separate elements; corrected. |
| Performance | Observed on one real Windows x64 host: Final build: 367 ms to native window handle, 7703 ms to UI QA checkpoint including automation overhead; 8 app/WebView2 processes, summed working set 413278208 bytes and private bytes 299884544. Not a minimum system requirement, not unique physical memory. |
| Hosted clean Windows CI | PASS for b9edc02, run 47127088819; user merge 71a028d. Hardening CI passed 47133029245 and main 05284d1. |
## Scope and limitations
Windows-first baseline; no hardware setting, registry, global PATH, WSL enablement, runtime installation, GPU stress test, network upload of inventory or production release. macOS native validation deferred, portable typed core retained. Exact project/workload compatibility, Vulkan/OpenGL/D3D12, non-NVIDIA CUDA alternatives, actual WSL runtime/kernel readiness, vendor OS servicing policy, multiple actual low/mid/high-end machines, ARM64 and minimum DevUnison resource requirements remain separately gated. Profiles are embedded reviewed snapshots, not live vendor requirements. Asset matching is not an install guarantee; extraction overhead/other disks and permissions need later validation. No production installer. See research/phase-4/RESEARCH.md and local-results.json.

## Final review after PR #1
Verified original code ancestry and no unexpected source changes in main. Added read-only WSL CLI/kernel version probe (actual 3.0.5.0 / 6.18.58.1-1), UTF-16 decode, removed legacy WSL optional feature as universal WSL2 prerequisite, generic unscoped OS remains unknown, foreign Linux asset mismatch, D3D12 null-output feature-level query (both observed adapters 12_1). 63 Rust, 5 frontend and 15 native smoke checks passed, clippy and builds passed. Vulkan/OpenGL renderer support, actual distro startup, OS lifecycle, ARM64/macOS and multi-host minimum benchmarks remain explicitly unverified. No system settings changed.
