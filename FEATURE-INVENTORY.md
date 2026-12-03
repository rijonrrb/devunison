# Feature inventory — Windows-first planning baseline
Source: the 33-section master instruction; this enumerates subfeatures by group to preserve scope. Each semicolon-delimited item receives a stable ID. Class C = feasible with conditions; P = prototype/implementation verification required; R = platform-restricted/deferred; N = universal guarantee not feasible. This is planning classification, not test or support status. Owning phase is primary; UI/security/documentation span all phases. Evidence and provider-specific research in WINDOWS-PROVIDER-MATRIX, API-INTEGRATIONS, FEASIBILITY-MATRIX, TEST-RESULTS, ARCHITECTURE and PHASE-EXECUTION-PLAN.

| ID | Spec | Feature | Phase | Class | Acceptance basis |
|---|---|---|---|---|---|
| I001 | 3/8 | development category selection (frontend/backend/full-stack/mobile/desktop/AI/data/game/DevOps/cloud/embedded) | 3 | C | typed catalog and per-provider evidence |
| I002 | 3/8 | language selection (20 target languages) | 3 | C | typed catalog and per-provider evidence |
| I003 | 3/8 | framework selection | 3 | C | typed catalog and per-provider evidence |
| I004 | 3/8 | library selection | 3 | C | typed catalog and per-provider evidence |
| I005 | 3/8 | runtime selection | 3 | C | typed catalog and per-provider evidence |
| I006 | 3/8 | SDK selection | 3 | C | typed catalog and per-provider evidence |
| I007 | 3/8 | package/build tool selection | 3 | C | typed catalog and per-provider evidence |
| I008 | 3/8 | popularity priority | 3 | C | typed catalog and per-provider evidence |
| I009 | 3/8 | support tier | 3 | C | typed catalog and per-provider evidence |
| I010 | 3/8 | version selection | 3 | C | typed catalog and per-provider evidence |
| I011 | 9 | setup wizard | 5 | C | trusted fixture guided workflow |
| I012 | 9 | existing dependency scan | 5 | C | trusted fixture guided workflow |
| I013 | 9 | hardware compatibility check | 5 | C | trusted fixture guided workflow |
| I014 | 9 | missing dependency report | 5 | C | trusted fixture guided workflow |
| I015 | 9 | version conflict report | 5 | C | trusted fixture guided workflow |
| I016 | 9 | installation plan | 5 | C | trusted fixture guided workflow |
| I017 | 9 | permission review | 5 | C | trusted fixture guided workflow |
| I018 | 9 | disk estimate | 5 | C | trusted fixture guided workflow |
| I019 | 9 | approval | 5 | C | trusted fixture guided workflow |
| I020 | 9 | download/install | 5 | C | trusted fixture guided workflow |
| I021 | 9 | post-install verification | 5 | C | trusted fixture guided workflow |
| I022 | 9 | project creation/import | 5 | C | trusted fixture guided workflow |
| I023 | 9 | environment setup | 5 | C | trusted fixture guided workflow |
| I024 | 9 | run project | 5 | C | trusted fixture guided workflow |
| I025 | 10 | system dependency detection | 5 | C | malformed/conflicting fixture tests, no execution on import |
| I026 | 10 | direct project dependency detection | 5 | C | malformed/conflicting fixture tests, no execution on import |
| I027 | 10 | transitive dependency resolution via native tool | 5 | C | malformed/conflicting fixture tests, no execution on import |
| I028 | 10 | installed runtime detection | 5 | C | malformed/conflicting fixture tests, no execution on import |
| I029 | 10 | SDK/compiler/build tool discovery | 5 | C | malformed/conflicting fixture tests, no execution on import |
| I030 | 10 | package manager detection | 5 | C | malformed/conflicting fixture tests, no execution on import |
| I031 | 10 | service detection | 5 | C | malformed/conflicting fixture tests, no execution on import |
| I032 | 10 | manifest parsing | 5 | C | malformed/conflicting fixture tests, no execution on import |
| I033 | 10 | lockfile parsing | 5 | C | malformed/conflicting fixture tests, no execution on import |
| I034 | 10 | missing extensions | 5 | C | malformed/conflicting fixture tests, no execution on import |
| I035 | 10 | version conflict | 5 | C | malformed/conflicting fixture tests, no execution on import |
| I036 | 10 | architecture mismatch | 5 | C | malformed/conflicting fixture tests, no execution on import |
| I037 | 10 | incomplete install | 5 | C | malformed/conflicting fixture tests, no execution on import |
| I038 | 10 | preserve lockfile | 5 | C | malformed/conflicting fixture tests, no execution on import |
| I039 | 10 | preserve existing project | 5 | C | malformed/conflicting fixture tests, no execution on import |
| I040 | 11 | stable channel | 3 | C | live metadata probes and cache/failure tests |
| I041 | 11 | LTS channel | 3 | C | live metadata probes and cache/failure tests |
| I042 | 11 | old versions | 3 | C | live metadata probes and cache/failure tests |
| I043 | 11 | preview/beta/RC channels | 3 | C | live metadata probes and cache/failure tests |
| I044 | 11 | release dates | 3 | C | live metadata probes and cache/failure tests |
| I045 | 11 | release notes | 3 | C | live metadata probes and cache/failure tests |
| I046 | 11 | EOL | 3 | C | live metadata probes and cache/failure tests |
| I047 | 11 | OS/arch | 3 | C | live metadata probes and cache/failure tests |
| I048 | 11 | asset links | 3 | C | live metadata probes and cache/failure tests |
| I049 | 11 | download sizes | 3 | C | live metadata probes and cache/failure tests |
| I050 | 11 | checksums | 3 | C | live metadata probes and cache/failure tests |
| I051 | 11 | publisher signatures | 3 | C | live metadata probes and cache/failure tests |
| I052 | 11 | refresh | 3 | C | live metadata probes and cache/failure tests |
| I053 | 11 | cache | 3 | C | live metadata probes and cache/failure tests |
| I054 | 11 | rate limits | 3 | C | live metadata probes and cache/failure tests |
| I055 | 11 | offline | 3 | C | live metadata probes and cache/failure tests |
| I056 | 11 | provider failure | 3 | C | live metadata probes and cache/failure tests |
| I057 | 11 | shared website metadata | 3 | C | live metadata probes and cache/failure tests |
| I058 | 11 | no automatic version mutation | 3 | C | live metadata probes and cache/failure tests |
| I059 | 12 | progress | 6 | C | range/validator/hash evidence, real assets and hostile archive tests |
| I060 | 12 | speed | 6 | C | range/validator/hash evidence, real assets and hostile archive tests |
| I061 | 12 | ETA | 6 | C | range/validator/hash evidence, real assets and hostile archive tests |
| I062 | 12 | file size | 6 | C | range/validator/hash evidence, real assets and hostile archive tests |
| I063 | 12 | pause | 6 | C | range/validator/hash evidence, real assets and hostile archive tests |
| I064 | 12 | resume | 6 | C | range/validator/hash evidence, real assets and hostile archive tests |
| I065 | 12 | cancel | 6 | C | range/validator/hash evidence, real assets and hostile archive tests |
| I066 | 12 | retry | 6 | C | range/validator/hash evidence, real assets and hostile archive tests |
| I067 | 12 | queue | 6 | C | range/validator/hash evidence, real assets and hostile archive tests |
| I068 | 12 | concurrency | 6 | C | range/validator/hash evidence, real assets and hostile archive tests |
| I069 | 12 | interrupted recovery | 6 | C | range/validator/hash evidence, real assets and hostile archive tests |
| I070 | 12 | SHA256 | 6 | C | range/validator/hash evidence, real assets and hostile archive tests |
| I071 | 12 | signature validation | 6 | C | range/validator/hash evidence, real assets and hostile archive tests |
| I072 | 12 | disk check | 6 | C | range/validator/hash evidence, real assets and hostile archive tests |
| I073 | 12 | temporary file safety | 6 | C | range/validator/hash evidence, real assets and hostile archive tests |
| I074 | 12 | history | 6 | C | range/validator/hash evidence, real assets and hostile archive tests |
| I075 | 12 | configurable location | 6 | C | range/validator/hash evidence, real assets and hostile archive tests |
| I076 | 12 | official source download | 6 | C | range/validator/hash evidence, real assets and hostile archive tests |
| I077 | 13 | EXE | 6 | C | disposable Windows installer test, journal and ownership |
| I078 | 13 | MSI | 6 | C | disposable Windows installer test, journal and ownership |
| I079 | 13 | MSIX | 6 | C | disposable Windows installer test, journal and ownership |
| I080 | 13 | ZIP | 6 | C | disposable Windows installer test, journal and ownership |
| I081 | 13 | DMG (mac deferred) | 6 | R | disposable Windows installer test, journal and ownership |
| I082 | 13 | PKG (mac deferred) | 6 | R | disposable Windows installer test, journal and ownership |
| I083 | 13 | TAR | 6 | C | disposable Windows installer test, journal and ownership |
| I084 | 13 | optional package managers | 6 | C | disposable Windows installer test, journal and ownership |
| I085 | 13 | location selection where supported | 6 | C | disposable Windows installer test, journal and ownership |
| I086 | 13 | privilege detection | 6 | C | disposable Windows installer test, journal and ownership |
| I087 | 13 | approval | 6 | C | disposable Windows installer test, journal and ownership |
| I088 | 13 | silent where supported | 6 | C | disposable Windows installer test, journal and ownership |
| I089 | 13 | interactive fallback | 6 | C | disposable Windows installer test, journal and ownership |
| I090 | 13 | progress | 6 | C | disposable Windows installer test, journal and ownership |
| I091 | 13 | logs | 6 | C | disposable Windows installer test, journal and ownership |
| I092 | 13 | verification | 6 | C | disposable Windows installer test, journal and ownership |
| I093 | 13 | failure recovery | 6 | C | disposable Windows installer test, journal and ownership |
| I094 | 13 | uninstall | 6 | C | disposable Windows installer test, journal and ownership |
| I095 | 13 | rollback where supported | 6 | C | disposable Windows installer test, journal and ownership |
| I096 | 14 | multiple versions | 7 | C | two versions and scoped environments |
| I097 | 14 | global default with consent | 7 | C | two versions and scoped environments |
| I098 | 14 | project-specific | 7 | C | two versions and scoped environments |
| I099 | 14 | session-specific | 7 | C | two versions and scoped environments |
| I100 | 14 | switch | 7 | C | two versions and scoped environments |
| I101 | 14 | pin | 7 | C | two versions and scoped environments |
| I102 | 14 | update notice | 7 | C | two versions and scoped environments |
| I103 | 14 | removal | 7 | C | two versions and scoped environments |
| I104 | 14 | compatibility warning | 7 | C | two versions and scoped environments |
| I105 | 14 | existing manager integration | 7 | C | two versions and scoped environments |
| I106 | 14 | no project breakage | 7 | C | two versions and scoped environments |
| I107 | 15 | CPU model | 4 | P | read-only native facts plus requirement evidence |
| I108 | 15 | architecture | 4 | P | read-only native facts plus requirement evidence |
| I109 | 15 | cores/threads | 4 | P | read-only native facts plus requirement evidence |
| I110 | 15 | RAM/available RAM | 4 | P | read-only native facts plus requirement evidence |
| I111 | 15 | GPU/VRAM | 4 | P | read-only native facts plus requirement evidence |
| I112 | 15 | storage capacity/free | 4 | P | read-only native facts plus requirement evidence |
| I113 | 15 | OS version | 4 | P | read-only native facts plus requirement evidence |
| I114 | 15 | virtualization | 4 | P | read-only native facts plus requirement evidence |
| I115 | 15 | driver | 4 | P | read-only native facts plus requirement evidence |
| I116 | 15 | CUDA | 4 | P | read-only native facts plus requirement evidence |
| I117 | 15 | graphics/compute | 4 | P | read-only native facts plus requirement evidence |
| I118 | 15 | WSL | 4 | P | read-only native facts plus requirement evidence |
| I119 | 15 | compatible/limited/incompatible/unknown | 4 | P | read-only native facts plus requirement evidence |
| I120 | 15 | official minimum/recommended/tested | 4 | P | read-only native facts plus requirement evidence |
| I121 | 15 | explain limitation | 4 | P | read-only native facts plus requirement evidence |
| I122 | 15 | physical device alternative | 4 | P | read-only native facts plus requirement evidence |
| I123 | 15 | Docker warning | 4 | P | read-only native facts plus requirement evidence |
| I124 | 15 | AI VRAM warning | 4 | P | read-only native facts plus requirement evidence |
| I125 | 15 | native iOS warning | 4 | P | read-only native facts plus requirement evidence |
| I126 | 15 | disk warning | 4 | P | read-only native facts plus requirement evidence |
| I127 | 15 | app requirements | 4 | P | read-only native facts plus requirement evidence |
| I128 | 15 | benchmark minimum | 4 | P | read-only native facts plus requirement evidence |
| I129 | 16 | local folder | 8 | C | trusted sample projects, no arbitrary script execution |
| I130 | 16 | Git clone | 8 | C | trusted sample projects, no arbitrary script execution |
| I131 | 16 | template | 8 | C | trusted sample projects, no arbitrary script execution |
| I132 | 16 | project type/framework/runtime detection | 8 | C | trusted sample projects, no arbitrary script execution |
| I133 | 16 | dependency analysis | 8 | C | trusted sample projects, no arbitrary script execution |
| I134 | 16 | config inspection | 8 | C | trusted sample projects, no arbitrary script execution |
| I135 | 16 | env detection | 8 | C | trusted sample projects, no arbitrary script execution |
| I136 | 16 | project settings | 8 | C | trusted sample projects, no arbitrary script execution |
| I137 | 16 | recent projects | 8 | C | trusted sample projects, no arbitrary script execution |
| I138 | 16 | favorites | 8 | C | trusted sample projects, no arbitrary script execution |
| I139 | 16 | workspaces | 8 | C | trusted sample projects, no arbitrary script execution |
| I140 | 16 | monorepos | 8 | C | trusted sample projects, no arbitrary script execution |
| I141 | 16 | multiple services | 8 | C | trusted sample projects, no arbitrary script execution |
| I142 | 16 | trust workflow | 8 | C | trusted sample projects, no arbitrary script execution |
| I143 | 17 | start | 8 | C | local fixture + real framework serve, owned process trees |
| I144 | 17 | stop | 8 | C | local fixture + real framework serve, owned process trees |
| I145 | 17 | restart | 8 | C | local fixture + real framework serve, owned process trees |
| I146 | 17 | build | 8 | C | local fixture + real framework serve, owned process trees |
| I147 | 17 | test | 8 | C | local fixture + real framework serve, owned process trees |
| I148 | 17 | live logs | 8 | C | local fixture + real framework serve, owned process trees |
| I149 | 17 | error detection | 8 | C | local fixture + real framework serve, owned process trees |
| I150 | 17 | suggest fixes | 8 | C | local fixture + real framework serve, owned process trees |
| I151 | 17 | port conflict | 8 | C | local fixture + real framework serve, owned process trees |
| I152 | 17 | browser launch | 8 | C | local fixture + real framework serve, owned process trees |
| I153 | 17 | env vars | 8 | C | local fixture + real framework serve, owned process trees |
| I154 | 17 | process monitoring | 8 | C | local fixture + real framework serve, owned process trees |
| I155 | 17 | simultaneous projects | 8 | C | local fixture + real framework serve, owned process trees |
| I156 | 17 | multiple services | 8 | C | local fixture + real framework serve, owned process trees |
| I157 | 17 | graceful shutdown | 8 | C | local fixture + real framework serve, owned process trees |
| I158 | 17 | crash detection | 8 | C | local fixture + real framework serve, owned process trees |
| I159 | 17 | optional restart | 8 | C | local fixture + real framework serve, owned process trees |
| I160 | 17 | migration approval | 8 | C | local fixture + real framework serve, owned process trees |
| I161 | 18 | Apache | 9 | C | vendor licensing, isolated service and recovery tests |
| I162 | 18 | Nginx | 9 | C | vendor licensing, isolated service and recovery tests |
| I163 | 18 | PHP | 9 | C | vendor licensing, isolated service and recovery tests |
| I164 | 18 | PHP-FPM or platform alternative | 9 | C | vendor licensing, isolated service and recovery tests |
| I165 | 18 | MySQL | 9 | C | vendor licensing, isolated service and recovery tests |
| I166 | 18 | MariaDB | 9 | C | vendor licensing, isolated service and recovery tests |
| I167 | 18 | PostgreSQL | 9 | C | vendor licensing, isolated service and recovery tests |
| I168 | 18 | Redis | 9 | C | vendor licensing, isolated service and recovery tests |
| I169 | 18 | MongoDB | 9 | C | vendor licensing, isolated service and recovery tests |
| I170 | 18 | install | 9 | C | vendor licensing, isolated service and recovery tests |
| I171 | 18 | configure | 9 | C | vendor licensing, isolated service and recovery tests |
| I172 | 18 | start/stop/restart | 9 | C | vendor licensing, isolated service and recovery tests |
| I173 | 18 | version | 9 | C | vendor licensing, isolated service and recovery tests |
| I174 | 18 | port configuration | 9 | C | vendor licensing, isolated service and recovery tests |
| I175 | 18 | conflict | 9 | C | vendor licensing, isolated service and recovery tests |
| I176 | 18 | health | 9 | C | vendor licensing, isolated service and recovery tests |
| I177 | 18 | config edit | 9 | C | vendor licensing, isolated service and recovery tests |
| I178 | 18 | logs | 9 | C | vendor licensing, isolated service and recovery tests |
| I179 | 18 | diagnostics | 9 | C | vendor licensing, isolated service and recovery tests |
| I180 | 18 | local domain | 9 | C | vendor licensing, isolated service and recovery tests |
| I181 | 18 | virtual host | 9 | C | vendor licensing, isolated service and recovery tests |
| I182 | 18 | local HTTPS | 9 | C | vendor licensing, isolated service and recovery tests |
| I183 | 18 | certificates | 9 | C | vendor licensing, isolated service and recovery tests |
| I184 | 18 | reverse proxy | 9 | C | vendor licensing, isolated service and recovery tests |
| I185 | 18 | multiple projects | 9 | C | vendor licensing, isolated service and recovery tests |
| I186 | 18 | backup/restore | 9 | C | vendor licensing, isolated service and recovery tests |
| I187 | 18 | XAMPP integration | 9 | C | vendor licensing, isolated service and recovery tests |
| I188 | 18 | Laragon integration | 9 | C | vendor licensing, isolated service and recovery tests |
| I189 | 18 | WampServer integration | 9 | C | vendor licensing, isolated service and recovery tests |
| I190 | 18 | MAMP integration | 9 | C | vendor licensing, isolated service and recovery tests |
| I191 | 18 | Herd integration | 9 | C | vendor licensing, isolated service and recovery tests |
| I192 | 18 | Docker/Podman integration | 9 | C | vendor licensing, isolated service and recovery tests |
| I193 | 18 | Homebrew services (mac deferred) | 9 | R | vendor licensing, isolated service and recovery tests |
| I194 | 18 | preserve external data | 9 | C | vendor licensing, isolated service and recovery tests |
| I195 | 19 | MySQL | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I196 | 19 | MariaDB | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I197 | 19 | PostgreSQL | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I198 | 19 | SQLite | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I199 | 19 | SQL Server | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I200 | 19 | MongoDB | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I201 | 19 | Redis | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I202 | 19 | Neon | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I203 | 19 | Supabase | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I204 | 19 | local/remote/cloud | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I205 | 19 | host/port/database/user/password | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I206 | 19 | connection string | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I207 | 19 | TLS | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I208 | 19 | SSH tunnel | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I209 | 19 | API key/token | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I210 | 19 | test/save/multiple connections | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I211 | 19 | schemas | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I212 | 19 | tables | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I213 | 19 | columns | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I214 | 19 | types | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I215 | 19 | PK/FK | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I216 | 19 | indexes | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I217 | 19 | constraints | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I218 | 19 | relationships | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I219 | 19 | views | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I220 | 19 | stored procedures where supported | 10 | C | engine-specific driver, TLS, scoped disposable fixture |
| I221 | 19 | create database/table | 10 | C | SQL dialect and read-only roles, transaction/cancel, import/restore |
| I222 | 19 | modify table/column | 10 | C | SQL dialect and read-only roles, transaction/cancel, import/restore |
| I223 | 19 | insert/edit/delete | 10 | C | SQL dialect and read-only roles, transaction/cancel, import/restore |
| I224 | 19 | search/filter/sort | 10 | C | SQL dialect and read-only roles, transaction/cancel, import/restore |
| I225 | 19 | pagination | 10 | C | SQL dialect and read-only roles, transaction/cancel, import/restore |
| I226 | 19 | bulk operations | 10 | C | SQL dialect and read-only roles, transaction/cancel, import/restore |
| I227 | 19 | SQL execution | 10 | C | SQL dialect and read-only roles, transaction/cancel, import/restore |
| I228 | 19 | query history | 10 | C | SQL dialect and read-only roles, transaction/cancel, import/restore |
| I229 | 19 | transaction | 10 | C | SQL dialect and read-only roles, transaction/cancel, import/restore |
| I230 | 19 | cancel | 10 | C | SQL dialect and read-only roles, transaction/cancel, import/restore |
| I231 | 19 | nonrelational UI | 10 | C | SQL dialect and read-only roles, transaction/cancel, import/restore |
| I232 | 19 | syntax highlighting | 10 | C | SQL dialect and read-only roles, transaction/cancel, import/restore |
| I233 | 19 | autocomplete | 10 | C | SQL dialect and read-only roles, transaction/cancel, import/restore |
| I234 | 19 | format | 10 | C | SQL dialect and read-only roles, transaction/cancel, import/restore |
| I235 | 19 | tabs | 10 | C | SQL dialect and read-only roles, transaction/cancel, import/restore |
| I236 | 19 | result grid | 10 | C | SQL dialect and read-only roles, transaction/cancel, import/restore |
| I237 | 19 | errors | 10 | C | SQL dialect and read-only roles, transaction/cancel, import/restore |
| I238 | 19 | execution time | 10 | C | SQL dialect and read-only roles, transaction/cancel, import/restore |
| I239 | 19 | CSV/JSON/SQL import/export | 10 | C | SQL dialect and read-only roles, transaction/cancel, import/restore |
| I240 | 19 | backup/restore | 10 | C | SQL dialect and read-only roles, transaction/cancel, import/restore |
| I241 | 19 | schema/data export | 10 | C | SQL dialect and read-only roles, transaction/cancel, import/restore |
| I242 | 19 | provider backups | 10 | C | SQL dialect and read-only roles, transaction/cancel, import/restore |
| I243 | 19 | read-only mode | 10 | C | SQL dialect and read-only roles, transaction/cancel, import/restore |
| I244 | 19 | destructive confirmation | 10 | C | SQL dialect and read-only roles, transaction/cancel, import/restore |
| I245 | 20 | direct SQL connection | 10 | C | mock APIs + authorized disposable live resources |
| I246 | 20 | management API | 10 | C | mock APIs + authorized disposable live resources |
| I247 | 20 | project/database discovery | 10 | C | mock APIs + authorized disposable live resources |
| I248 | 20 | branch management | 10 | C | mock APIs + authorized disposable live resources |
| I249 | 20 | connection info | 10 | C | mock APIs + authorized disposable live resources |
| I250 | 20 | compute/usage | 10 | C | mock APIs + authorized disposable live resources |
| I251 | 20 | project management | 10 | C | mock APIs + authorized disposable live resources |
| I252 | 20 | provider backups | 10 | C | mock APIs + authorized disposable live resources |
| I253 | 20 | Supabase storage/auth/Edge Functions/RLS | 10 | C | mock APIs + authorized disposable live resources |
| I254 | 20 | Neon projects/branches/databases/roles/compute | 10 | C | mock APIs + authorized disposable live resources |
| I255 | 20 | scope/plan/rate checks | 10 | C | mock APIs + authorized disposable live resources |
| I256 | 21 | native vault | 2 | P | per-phase adversarial tests, actual audit phase12 |
| I257 | 21 | no plaintext/commit/log/server secret leakage | 2 | P | per-phase adversarial tests, actual audit phase12 |
| I258 | 21 | least privilege | 2 | P | per-phase adversarial tests, actual audit phase12 |
| I259 | 21 | scoped IPC | 2 | P | per-phase adversarial tests, actual audit phase12 |
| I260 | 21 | input validation | 2 | P | per-phase adversarial tests, actual audit phase12 |
| I261 | 21 | path traversal prevention | 2 | P | per-phase adversarial tests, actual audit phase12 |
| I262 | 21 | command injection prevention | 2 | P | per-phase adversarial tests, actual audit phase12 |
| I263 | 21 | SQL injection prevention | 2 | P | per-phase adversarial tests, actual audit phase12 |
| I264 | 21 | safe process execution | 2 | P | per-phase adversarial tests, actual audit phase12 |
| I265 | 21 | TLS | 2 | P | per-phase adversarial tests, actual audit phase12 |
| I266 | 21 | integrity | 2 | P | per-phase adversarial tests, actual audit phase12 |
| I267 | 21 | vulnerability scanning | 2 | P | per-phase adversarial tests, actual audit phase12 |
| I268 | 21 | secret scan | 2 | P | per-phase adversarial tests, actual audit phase12 |
| I269 | 21 | redaction | 2 | P | per-phase adversarial tests, actual audit phase12 |
| I270 | 21 | destructive approval | 2 | P | per-phase adversarial tests, actual audit phase12 |
| I271 | 21 | safe temp cleanup | 2 | P | per-phase adversarial tests, actual audit phase12 |
| I272 | 21 | supply chain | 2 | P | per-phase adversarial tests, actual audit phase12 |
| I273 | 21 | security audit | 2 | P | per-phase adversarial tests, actual audit phase12 |
| I274 | 21 | package script trust | 2 | P | per-phase adversarial tests, actual audit phase12 |
| I275 | 22 | intro | 11 | C | static public data and signed metadata, no private credentials |
| I276 | 22 | features | 11 | C | static public data and signed metadata, no private credentials |
| I277 | 22 | desktop download | 11 | C | static public data and signed metadata, no private credentials |
| I278 | 22 | OS download options | 11 | C | static public data and signed metadata, no private credentials |
| I279 | 22 | requirements | 11 | C | static public data and signed metadata, no private credentials |
| I280 | 22 | supported catalog | 11 | C | static public data and signed metadata, no private credentials |
| I281 | 22 | live versions | 11 | C | static public data and signed metadata, no private credentials |
| I282 | 22 | compatibility | 11 | C | static public data and signed metadata, no private credentials |
| I283 | 22 | guides | 11 | C | static public data and signed metadata, no private credentials |
| I284 | 22 | changelog | 11 | C | static public data and signed metadata, no private credentials |
| I285 | 22 | release notes | 11 | C | static public data and signed metadata, no private credentials |
| I286 | 22 | GitHub | 11 | C | static public data and signed metadata, no private credentials |
| I287 | 22 | contribution | 11 | C | static public data and signed metadata, no private credentials |
| I288 | 22 | FAQ | 11 | C | static public data and signed metadata, no private credentials |
| I289 | 22 | security | 11 | C | static public data and signed metadata, no private credentials |
| I290 | 22 | issues | 11 | C | static public data and signed metadata, no private credentials |
| I291 | 22 | privacy | 11 | C | static public data and signed metadata, no private credentials |
| I292 | 22 | shared catalog/cache | 11 | C | static public data and signed metadata, no private credentials |
| I293 | 22 | offline desktop | 11 | C | static public data and signed metadata, no private credentials |
| I294 | 22 | no mandatory account | 11 | C | static public data and signed metadata, no private credentials |
| I295 | 23 | dashboard | 2 | C | UI acceptance in owning module and P12 |
| I296 | 23 | projects | 2 | C | UI acceptance in owning module and P12 |
| I297 | 23 | catalog | 2 | C | UI acceptance in owning module and P12 |
| I298 | 23 | setup | 2 | C | UI acceptance in owning module and P12 |
| I299 | 23 | dependencies | 2 | C | UI acceptance in owning module and P12 |
| I300 | 23 | runtimes | 2 | C | UI acceptance in owning module and P12 |
| I301 | 23 | downloads | 2 | C | UI acceptance in owning module and P12 |
| I302 | 23 | installations | 2 | C | UI acceptance in owning module and P12 |
| I303 | 23 | servers | 2 | C | UI acceptance in owning module and P12 |
| I304 | 23 | databases | 2 | C | UI acceptance in owning module and P12 |
| I305 | 23 | cloud | 2 | C | UI acceptance in owning module and P12 |
| I306 | 23 | compatibility | 2 | C | UI acceptance in owning module and P12 |
| I307 | 23 | logs | 2 | C | UI acceptance in owning module and P12 |
| I308 | 23 | settings | 2 | C | UI acceptance in owning module and P12 |
| I309 | 23 | updates | 2 | C | UI acceptance in owning module and P12 |
| I310 | 23 | search | 2 | C | UI acceptance in owning module and P12 |
| I311 | 23 | progress/loading/empty states | 2 | C | UI acceptance in owning module and P12 |
| I312 | 23 | actionable errors | 2 | C | UI acceptance in owning module and P12 |
| I313 | 23 | toasts | 2 | C | UI acceptance in owning module and P12 |
| I314 | 23 | confirmations | 2 | C | UI acceptance in owning module and P12 |
| I315 | 23 | shortcuts | 2 | C | UI acceptance in owning module and P12 |
| I316 | 23 | dark/light | 2 | C | UI acceptance in owning module and P12 |
| I317 | 23 | accessibility | 2 | C | UI acceptance in owning module and P12 |
| I318 | 23 | responsive layout | 2 | C | UI acceptance in owning module and P12 |
| I319 | 23 | configurable paths | 2 | C | UI acceptance in owning module and P12 |
| I320 | 23 | tray | 2 | C | UI acceptance in owning module and P12 |
| I321 | 24 | language/runtime/framework/package/download/installer/runner/service/database/cloud/OS adapters | 3 | C | schema validation, unsupported typed status, reviewed strategies |
| I322 | 24 | platform/arch/version/prerequisite/detect/install/verify/limitations manifest | 3 | C | schema validation, unsupported typed status, reviewed strategies |
| I323 | 24 | no unsigned remote command | 3 | C | schema validation, unsupported typed status, reviewed strategies |
| I324 | 24 | contribution protocol | 3 | C | schema validation, unsupported typed status, reviewed strategies |
| I325 | 6/7 | Rust/Tauri/React/TS/Tailwind | 2 | P | Windows compile+launch and CI; mac work deferred |
| I326 | 6/7 | SQLite/Tokio/Reqwest | 2 | P | Windows compile+launch and CI; mac work deferred |
| I327 | 6/7 | Windows x64 | 2 | P | Windows compile+launch and CI; mac work deferred |
| I328 | 6/7 | Windows ARM64 (unverified) | 2 | P | Windows compile+launch and CI; mac work deferred |
| I329 | 6/7 | mac Intel (deferred) | 2 | R | Windows compile+launch and CI; mac work deferred |
| I330 | 6/7 | mac ARM64 (deferred) | 2 | R | Windows compile+launch and CI; mac work deferred |
| I331 | 6/7 | portable core | 2 | P | Windows compile+launch and CI; mac work deferred |
| I332 | 6/7 | system/files/process/env/PATH/install/runtime/service/privilege/credential/domain/TLS/update/package abstractions | 2 | P | Windows compile+launch and CI; mac work deferred |
| I333 | 6/7 | CI | 2 | P | Windows compile+launch and CI; mac work deferred |
| I334 | 6/7 | signing/notarization | 2 | P | Windows compile+launch and CI; mac work deferred |
| I335 | 25–33 | phase objectives/scope/dependencies/tasks/acceptance/test/security/performance/platform/deliverables/status/issues | 12 | C | phase gates and evidence; governance across all phases |
| I336 | 25–33 | unit/integration/frontend/E2E/cross-platform/installer/download/conflict/DB/credential/process/performance/regression/security tests | 12 | C | phase gates and evidence; governance across all phases |
| I337 | 25–33 | disposable fixtures | 12 | C | phase gates and evidence; governance across all phases |
| I338 | 25–33 | low/mid/high benchmark | 12 | C | phase gates and evidence; governance across all phases |
| I339 | 25–33 | E drive preference | 12 | C | phase gates and evidence; governance across all phases |
| I340 | 25–33 | no system changes without approval | 12 | C | phase gates and evidence; governance across all phases |
| I341 | 25–33 | stable public MIT main | 12 | C | phase gates and evidence; governance across all phases |
| I342 | 25–33 | format/lint/secret review | 12 | C | phase gates and evidence; governance across all phases |
| I343 | 25–33 | docs and checkpoints | 12 | C | phase gates and evidence; governance across all phases |
| I344 | 25–33 | cost controls | 12 | C | phase gates and evidence; governance across all phases |
| I345 | 25–33 | no false background | 12 | C | phase gates and evidence; governance across all phases |
| I346 | 25–33 | approved release | 12 | C | phase gates and evidence; governance across all phases |
| L01 | 13 | Universal silent install/custom path for all third-party installers | 6 | N | vendor restrictions; interactive fallback |
| L02 | 13 | Universal rollback for arbitrary installers | 6 | N | supported undo/owned artifacts only |
| L03 | 7/15 | Native iOS build on Windows | 11 | R | macOS/Xcode later |
| L04 | 8 | Guarantee every framework/version works | all | N | per-provider verified support tiers |

Inventory count: 346 scoped subfeature rows plus 4 explicit limitations. Grouped UI/adapter items are expanded further in implementation tickets. These classifications do not constitute an independently audited atomic feasibility percentage; exact-version research remains mandatory.
