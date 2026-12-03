# Phase 3 — Windows-first catalog acceptance
Date: 2026-12-03. Code verified at 3136675891dda5a2d61846e2c76f8ab85dd454d7. Hosted CI passed: https://github.com/rijonrrb/devunison/actions/runs/47090632685.
| Gate | Evidence |
|---|---|
| Typed catalog and schema | PASS 156 entries, 20 languages, 54 framework entries, 7 library entries, explicit support tiers |
| Live release discovery | PASS 9 providers, 3487 normalized records, 15219 asset references in final live run |
| Stable/LTS/channel/platform filters | PASS implementation, fixture and native Node selection; optional fields remain unknown |
| Cache/offline/recovery | PASS fixture and disk reopen, 6h TTL, retry cooldown, 429 backoff, native offline empty cache, offline export |
| Metadata security | PASS strict schema, HTTPS allowlist, no redirects, response bounds, Ed25519 verification primitive valid/tamper/wrong-key tests |
| Shared website contract | PASS exact exported catalog/revision/provider identity, local HTTP preview |
| Regression | PASS 24 catalog + 13 foundation Rust tests, 5 frontend model tests, 9 native smoke checks; fmt/clippy/TS/build |
| Clean Windows CI | PASS exact code commit |
| Dependency review | PASS scoped OSV review; patched crypto advisory, remaining flagged packages absent from Windows x64 tree |
| Local synchronization | UNVERIFIED following Desktop Commander timeout; local source and executable were successfully built before disconnection |
## Decision and limitations
Windows-first Phase 3 implementation baseline and its verified scope are complete. No claim of exhaustive provider coverage: nine live adapters, others catalog-only; JDK Windows x64 GA history limited, Rust current stable/beta only, other providers bounded by feed and adapter. No ETag/Last-Modified conditional HTTP, no production signing key/remote catalog update, no hosted website or scheduled website publication; only signed metadata design/verification primitive and local shared contract. These outstanding master specification items remain explicitly tracked for catalog hardening before production release. Installation, binary publisher signature verification and hardware compatibility belong to later gates. macOS native testing deferred. No production release. See research/phase-3/VERIFIED-CHECKPOINT.md for reproducible evidence and resolved failures.
