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
| Local synchronization | PASS: reconnected, preserved local drafts and fast-forwarded Phase 3 branch; final main integration completed at 4966d9f |
## Decision and limitations
Windows-first Phase 3 implementation baseline and its verified scope are complete. No claim of exhaustive provider coverage: nine live adapters, others catalog-only; JDK Windows x64 GA history limited, Rust current stable/beta only, other providers bounded by feed and adapter. Conditional ETag/Last-Modified HTTP now implemented; no production signing key/remote catalog update, no hosted website or scheduled website publication; only signed metadata design/verification primitive and local shared contract. These outstanding master specification items remain explicitly tracked for catalog hardening before production release. Installation, binary publisher signature verification and hardware compatibility belong to later gates. macOS native testing deferred. No production release. See research/phase-3/VERIFIED-CHECKPOINT.md for reproducible evidence and resolved failures.

## Final hardening recheck (8eb222b)
- PASS 28 catalog and 13 foundation Rust tests, 5 frontend tests, 9 Windows smoke checks; formatting, lint, typecheck, build.
- PASS 304 reuse, changed 200 body, 304 without validator rejected, failed feed batch not committed, 403 exhausted API budget distinguished from generic denial. Cache bound 24 MiB per feed, 64 MiB/96 endpoints per batch.
- Latest live recheck: 8 fresh, Composer GitHub history endpoint 403 with quota 0; 100 validated previous release records correctly retained stale with retry cooldown. All 3,487 records retained. Export contract and offline reload passed. Previous all-nine successful live run is historical evidence, not current availability.
- CI for hardening commit: https://github.com/rijonrrb/devunison/actions/runs/47096040997; verified successful; integrated at 4966d9f before Phase 4.
