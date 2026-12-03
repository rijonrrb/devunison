# Master specification traceability — initial section-level map
Source: user's 33-section DevUnison master instruction in conversation. This map preserves scope; not an exhaustive atomic feature inventory. Each section remains open until its implementation and acceptance tests are complete.

| Spec section | Owner phase(s) | Evidence / planned deliverable |
|---|---|---|
| 1 Role/sequence | 1–12 | MASTER-ROADMAP, phase gates |
| 2 Identity | 1 | existing public MIT repository and E drive confirmed |
| 3 Vision | 1,11 | full categories retained; MVP narrower than eventual platform |
| 4 Research | 1 | RESEARCH-REPORT, API-INTEGRATIONS; competitor queue open |
| 5 Feasibility | 1 | 42 grouped rows; atomic mapping pending |
| 6 Preferred stack | 1,2 | architecture evaluation; Rust compiler probe only |
| 7 Cross-platform | 2,12 | OS adapters and CI; macOS actual testing open |
| 8 Technology catalog | 3,11 | 20 language seed, framework/tool candidates |
| 9 Setup wizard | 3–8 | guided selection, review, approval, verification |
| 10 Dependency engine | 5–7 | manifests, native resolvers, project trust |
| 11 Live catalog | 3 | seven feed checks, stable/LTS filter and stale policy |
| 12 Download manager | 6 | resume/hash fixture; real download pending |
| 13 Installer | 6 | native formats, ownership, recovery, approval |
| 14 Runtime manager | 7 | project-specific environments, pinning, versions |
| 15 Hardware checker | 4 | detect/requirements/unknown and test plan |
| 16 Projects | 8 | import/create/clone/monorepos/workspaces |
| 17 Runner | 8 | child process probes, logs/ports/tree cleanup pending |
| 18 Services | 9 | native and integration modes; provider tests pending |
| 19 Database manager | 10 | SQLite probe; SQL/NoSQL dialects and UI pending |
| 20 Neon/Supabase | 10 | direct SQL vs management API; authorized tests pending |
| 21 Security | all | SECURITY-GUIDELINES and preliminary SECURITY-AUDIT |
| 22 Website | 3,11 | shared metadata, downloads/docs/security and offline |
| 23 UI/UX | 2–12 | navigation, accessibility and responsive desktop layout |
| 24 Provider architecture | 2,3 | typed metadata, reviewed strategy IDs |
| 25 Roadmap | 1 | 12 phase master plan |
| 26 Phase execution | all | acceptance criteria, tests, deliverables |
| 27 QA | all | TEST-RESULTS, BENCHMARK-RESULTS |
| 28 Environment | all | E drive, no unapproved global/system changes |
| 29 Git | all | keep main stable, small validated commits, no force push |
| 30 Docs | all | update durable records; missing docs tracked |
| 31 Autonomy | all | checkpoints and blocker reporting, no fictional background |
| 32 Cost | all | free first, no spend without approval |
| 33 Immediate instruction | 1 | research before production code |

## Phase 1 exit conditions
1. Complete atomic requirements mapping, not just section map. 2. Official runtime/package/framework asset and license evidence for MVP plus explicit deferred providers. 3. Architecture decision records, platform adapters, threat model and test plan. 4. Windows/macOS support evidence and CI plan, clearly distinguish untested architectures. 5. Verify risk-critical prototypes: Rust Tauri compile, metadata validation, real download integrity, isolated runtime lifecycle and safe project-run fixture. 6. Preserve unresolved restrictions and explicitly defer feature support rather than block unrelated work. Do not declare gate passed before review. No production implementation yet.

## Windows-first gate update
Prior broad Phase 1 gate superseded by PHASE-1-CLOSURE.md after owner changed platform priority. Full long-term scope remains mapped in the 33-section map. Exact atomic acceptance checks generated at feature delivery from master spec, phase plan and provider matrix; section map is not independent atomic verification. No macOS build/test prerequisite now.

Feature inventory added: 346 distinct scoped subfeature IDs and four explicit limitations in FEATURE-INVENTORY.md. This supplements the section map; grouped entries will be refined into implementation acceptance tests, not counted as already verified.
