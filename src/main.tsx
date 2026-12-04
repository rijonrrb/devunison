import Dependencies from "./dependencies";
import Compatibility from "./compatibility";
import TechnologyCatalog from "./catalog";
import React, { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import type { Dashboard, Page, Theme } from "./types";
import "./style.css";
import {
  navigation,
  pages,
  searchPages,
  formatMemory,
  readableError,
} from "./ui-model";
const paths: Record<string, React.ReactNode> = {
  grid: (
    <>
      <rect x="3" y="3" width="7" height="7" rx="1" />
      <rect x="14" y="3" width="7" height="7" rx="1" />
      <rect x="3" y="14" width="7" height="7" rx="1" />
      <rect x="14" y="14" width="7" height="7" rx="1" />
    </>
  ),
  folder: <path d="M3 7V5h7l2 2h9v13H3z" />,
  layers: (
    <>
      <path d="m12 3 10 5-10 5L2 8zM2 12l10 5 10-5M2 16l10 5 10-5" />
    </>
  ),
  sliders: (
    <>
      <path d="M4 6h16M4 12h16M4 18h16" />
      <circle cx="8" cy="6" r="2" />
      <circle cx="16" cy="12" r="2" />
      <circle cx="10" cy="18" r="2" />
    </>
  ),
  box: <path d="m12 3 9 5v9l-9 5-9-5V8zM3 8l9 5 9-5M12 13v9" />,
  code: <path d="m8 6-6 6 6 6m8-12 6 6-6 6m-3-15-2 18" />,
  download: <path d="M12 3v12m-5-5 5 5 5-5M4 17v4h16v-4" />,
  check: <path d="M4 12l5 5L20 6" />,
  server: (
    <>
      <rect x="3" y="3" width="18" height="7" rx="2" />
      <rect x="3" y="14" width="18" height="7" rx="2" />
      <path d="M6 6.5h2M6 17.5h2" />
    </>
  ),
  database: (
    <>
      <ellipse cx="12" cy="5" rx="9" ry="3" />
      <path d="M3 5v14c0 4 18 4 18 0V5M3 12c0 4 18 4 18 0" />
    </>
  ),
  cloud: <path d="M6 18a5 5 0 0 1-1-10 7 7 0 0 1 13-1 5 5 0 0 1 0 11z" />,
  monitor: (
    <>
      <rect x="3" y="3" width="18" height="14" rx="2" />
      <path d="M12 17v4m-5 0h10" />
    </>
  ),
  activity: <path d="M2 12h5l3-8 4 16 3-8h5" />,
  settings: (
    <>
      <circle cx="12" cy="12" r="3" />
      <path d="M12 2v3m0 14v3M2 12h3m14 0h3M5 5l2 2m10 10 2 2M5 19l2-2M17 7l2-2" />
    </>
  ),
  refresh: <path d="M20 7v5h-5M20 12a8 8 0 1 0-2 6" />,
};
function Icon({ name }: { name: string }) {
  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 24 24"
      width="18"
      height="18"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.6"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      {paths[name] ?? paths.box}
    </svg>
  );
}
function Activity({ data }: { data: Dashboard }) {
  return (
    <div className="activity-list">
      {data.events.length === 0 ? (
        <p className="muted">No activity yet.</p>
      ) : (
        data.events.map((e) => (
          <div className="event" key={e.id}>
            <span className="event-dot" />
            <div>
              <strong>{e.message}</strong>
              <small>
                {e.kind} · {e.created_at} UTC
              </small>
            </div>
          </div>
        ))
      )}
    </div>
  );
}
function App() {
  const [data, setData] = useState<Dashboard | null>(null),
    [page, setPage] = useState<Page>("Overview"),
    [error, setError] = useState(""),
    [busy, setBusy] = useState(false),
    [query, setQuery] = useState("");
  const [toast, setToast] = useState("");
  async function refresh() {
    setBusy(true);
    setError("");
    try {
      setData(await invoke<Dashboard>("dashboard"));
    } catch (e) {
      setError(readableError(e));
    } finally {
      setBusy(false);
    }
  }
  useEffect(() => {
    void refresh();
  }, []);
  useEffect(() => {
    if (!data) return;
    document.documentElement.dataset.theme = data.theme;
  }, [data?.theme]);
  useEffect(() => {
    if (!toast) return;
    const timer = setTimeout(() => setToast(""), 2800);
    return () => clearTimeout(timer);
  }, [toast]);
  useEffect(() => {
    if (!data?.smoke_test) return;
    void (async () => {
      const original = data.theme;
      const next: Theme = original === "dark" ? "light" : "dark";
      let theme_persisted = false,
        invalid_theme_rejected = false,
        restricted_denied = false,
        unknown_denied = false;
      try {
        await invoke("set_theme", { theme: next });
        const fresh = await invoke<Dashboard>("dashboard");
        theme_persisted = fresh.theme === next;
        await invoke("set_theme", { theme: original });
      } catch {}
      try {
        await invoke("set_theme", { theme: "invalid" });
      } catch {
        invalid_theme_rejected = true;
      }
      try {
        await invoke("restricted_probe");
      } catch {
        restricted_denied = true;
      }
      try {
        await invoke("not_a_command");
      } catch {
        unknown_denied = true;
      }
      const rendered =
        document.querySelector('[data-smoke="dashboard"]') !== null;
      let catalog_loaded = false,
        catalog_offline = false,
        invalid_provider_denied = false,
        supplemental_catalog_loaded = false,
        invalid_observation_denied = false;
      try {
        const c = await invoke<{ entries: unknown[]; schema_version: number }>(
          "catalog_list",
        );
        catalog_loaded = c.schema_version === 1 && c.entries.length >= 150;
        const v = await invoke<{ status: string; snapshot: unknown }>(
          "catalog_versions",
          { provider: "node", refresh: false, offline: true },
        );
        catalog_offline = v.status === "empty" && v.snapshot === null;
        const o = await invoke<{
          observations: { entry: string; confidence: string }[];
          daily: { enabled: boolean; sources: number };
        }>("catalog_observations");
        supplemental_catalog_loaded =
          o.observations.length === 57 &&
          o.daily.sources >= 139 &&
          !o.daily.enabled &&
          o.observations.some(
            (x) =>
              x.entry === "ruby" && x.confidence === "third_party_metadata",
          );
      } catch {}
      try {
        await invoke("catalog_versions", {
          provider: "https://evil.invalid",
          refresh: true,
          offline: false,
        });
      } catch {
        invalid_provider_denied = true;
      }
      try {
        await invoke("catalog_refresh_observation", {
          entry: "https://evil.invalid",
        });
      } catch {
        invalid_observation_denied = true;
      }
      setPage("Technology catalog");
      let catalog_rendered = false;
      for (let attempt = 0; attempt < 30; attempt++) {
        await new Promise((resolve) => setTimeout(resolve, 100));
        if (
          document.querySelectorAll(".catalog-list .catalog-item").length >= 150
        ) {
          catalog_rendered = true;
          break;
        }
      }
      let hardware_loaded = false,
        compatibility_rendered = false,
        invalid_profile_denied = false;
      try {
        const h = await invoke<{
          hardware: { os: string; total_memory: number | null };
          profiles: unknown[];
        }>("hardware_scan", { refresh: false });
        hardware_loaded =
          h.hardware.os === "windows" &&
          h.hardware.total_memory !== null &&
          h.profiles.length > 150;
        const r = await invoke<{ status: string }>("compatibility_assess", {
          profileId: "xcode",
          volume: null,
          extraMib: 0,
        });
        hardware_loaded = hardware_loaded && r.status === "incompatible";
      } catch {}
      try {
        await invoke("compatibility_assess", {
          profileId: "../bad",
          volume: null,
          extraMib: 0,
        });
      } catch {
        invalid_profile_denied = true;
      }
      let invalid_volume_denied = false,
        oversized_estimate_denied = false,
        release_empty_cache = false;
      try {
        await invoke("compatibility_assess", {
          profileId: "wsl-os",
          volume: "../bad",
          extraMib: 0,
        });
      } catch {
        invalid_volume_denied = true;
      }
      try {
        await invoke("compatibility_assess", {
          profileId: "wsl-os",
          volume: null,
          extraMib: 1048577,
        });
      } catch {
        oversized_estimate_denied = true;
      }
      try {
        const r = await invoke<{
          release_found: boolean;
          cache_status: string;
        }>("release_asset_check", {
          provider: "node",
          version: "v1.0.0",
          channel: "stable",
          volume: null,
        });
        release_empty_cache = !r.release_found && r.cache_status === "empty";
      } catch {}
      setPage("Compatibility");
      for (let attempt = 0; attempt < 50; attempt++) {
        await new Promise((resolve) => setTimeout(resolve, 100));
        if (
          document.querySelector('[data-compat="facts"]') &&
          document.querySelector('[data-compat="assessment"]')
        ) {
          compatibility_rendered = true;
          break;
        }
      }
      let dependency_fixture_loaded = false,
        dependency_rendered = false,
        setup_rendered = false,
        invalid_dependency_page_denied = false,
        invalid_target_denied = false,
        invalid_probe_denied = false,
        invalid_resolver_denied = false,
        installed_evidence_loaded = false,
        lock_metadata_loaded = false,
        invalid_native_adapters_denied = false;
      try {
        const d = await invoke<{
          generation: number;
          files: number;
          locked: number;
          edges: number;
          executable: boolean;
        }>("dependency_smoke_fixture");
        dependency_fixture_loaded =
          d.files === 4 && d.locked === 2 && d.edges === 1 && !d.executable;
        const page = await invoke<{ total: number; rows: unknown[] }>(
          "dependency_page",
          {
            table: "locked",
            generation: d.generation,
            offset: 0,
            limit: 1,
            search: "",
          },
        );
        dependency_fixture_loaded =
          dependency_fixture_loaded &&
          page.total === 2 &&
          page.rows.length === 1;
        try {
          await invoke("dependency_page", {
            table: "locked",
            generation: d.generation,
            offset: 0,
            limit: 101,
            search: "",
          });
        } catch {
          invalid_dependency_page_denied = true;
        }
        try {
          await invoke("dependency_preset", {
            target: "../invalid",
            frameworkVersion: null,
            version: null,
          });
        } catch {
          invalid_target_denied = true;
        }
        const installed = await invoke<{ total: number; rows: unknown[] }>(
          "dependency_page",
          {
            table: "installed",
            generation: d.generation,
            offset: 0,
            limit: 20,
            search: "",
          },
        );
        installed_evidence_loaded =
          installed.total > 0 && installed.rows.length > 0;
        const lp = await invoke<{ total: number; rows: { status: string }[] }>(
          "dependency_page",
          {
            table: "lock_installed",
            generation: d.generation,
            offset: 0,
            limit: 10,
            search: "",
          },
        );
        lock_metadata_loaded =
          lp.total === 2 && lp.rows.every((r) => r.status === "not_observed");
        let denied = 0;
        for (const cmd of [
          "dependency_validate_composer",
          "dependency_validate_python",
          "dependency_validate_pnpm",
          "dependency_validate_yarn",
          "dependency_validate_go",
          "dependency_validate_bun",
        ]) {
          try {
            await invoke(cmd, {
              generation: d.generation,
              path: "invalid.exe",
            });
          } catch {
            denied++;
          }
        }
        invalid_native_adapters_denied = denied === 6;
        try {
          await invoke("dependency_probe_candidate", {
            generation: d.generation,
            path: "invalid.exe",
            tool: "node",
            mode: "clean",
          });
        } catch {
          invalid_probe_denied = true;
        }
        try {
          await invoke("dependency_resolve_npm", {
            generation: d.generation,
            path: "invalid.exe",
          });
        } catch {
          invalid_resolver_denied = true;
        }
        setPage("Dependencies");
        for (let i = 0; i < 60; i++) {
          await new Promise((r) => setTimeout(r, 100));
          if (document.querySelector('[data-deps="overview"]')) {
            dependency_rendered = true;
            break;
          }
        }
        setPage("Environment setup");
        for (let i = 0; i < 60; i++) {
          await new Promise((r) => setTimeout(r, 100));
          if (document.querySelector('[data-deps="wizard"]')) {
            setup_rendered = true;
            break;
          }
        }
        const p = await invoke<{ checks: unknown[]; executable: boolean }>(
          "dependency_preset",
          { target: "node", frameworkVersion: null, version: null },
        );
        setup_rendered = setup_rendered && p.checks.length > 0 && !p.executable;
      } catch {}
      await invoke("report_smoke", {
        result: {
          rendered,
          theme_persisted,
          invalid_theme_rejected,
          restricted_denied,
          unknown_denied,
          catalog_loaded,
          catalog_rendered,
          catalog_offline,
          invalid_provider_denied,
          supplemental_catalog_loaded,
          invalid_observation_denied,
          hardware_loaded,
          compatibility_rendered,
          invalid_profile_denied,
          invalid_volume_denied,
          oversized_estimate_denied,
          release_empty_cache,
          dependency_fixture_loaded,
          dependency_rendered,
          setup_rendered,
          invalid_dependency_page_denied,
          invalid_target_denied,
          invalid_probe_denied,
          invalid_resolver_denied,
          installed_evidence_loaded,
          lock_metadata_loaded,
          invalid_native_adapters_denied,
        },
      }).catch((e) => setError(readableError(e)));
    })();
  }, [data?.smoke_test]);
  async function changeTheme(theme: Theme) {
    setBusy(true);
    setError("");
    try {
      setData(await invoke<Dashboard>("set_theme", { theme }));
      setToast("Appearance preference saved");
    } catch (e) {
      setError(readableError(e));
    } finally {
      setBusy(false);
    }
  }
  const selected = pages.find((x) => x.name === page)!;
  const matches = searchPages(query).filter((i) => i.phase <= 5);
  return (
    <div className="shell">
      <aside className="sidebar">
        <div className="brand">
          <div className="brand-mark">
            <span />
            <span />
            <span />
          </div>
          <div>
            <strong>DevUnison</strong>
            <small>DEVELOPER CONTROL CENTER</small>
          </div>
        </div>
        <div className="workspace">
          <span className="status-dot" />
          <div>
            Local workspace<small>Windows-first foundation</small>
          </div>
        </div>
        <nav aria-label="Main navigation">
          {navigation
            .filter((g) => g.items.some((i) => i.phase <= 5))
            .map((g) => (
              <div className="nav-group" key={g.group}>
                <h2>{g.group}</h2>
                {g.items
                  .filter((i) => i.phase <= 5)
                  .map((item) => (
                    <button
                      key={item.name}
                      className={page === item.name ? "nav active" : "nav"}
                      aria-current={page === item.name ? "page" : undefined}
                      onClick={() => {
                        setPage(item.name);
                        setQuery("");
                      }}
                    >
                      <Icon name={item.icon} />
                      <span>{item.name}</span>
                    </button>
                  ))}
              </div>
            ))}
        </nav>
        <div className="sidebar-footer">
          <span className="status-dot" />
          Local-first · MIT
          <span className="version">v{data?.version ?? "0.2.0"}</span>
        </div>
      </aside>
      <main className="main">
        <header className="topbar">
          <div className="crumb">
            Workspace <span>/</span> {page}
          </div>
          <div className="top-actions">
            <div className="search">
              <label className="sr-only" htmlFor="search">
                Find a section
              </label>
              <input
                id="search"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder="Find a section..."
                autoComplete="off"
              />
              {query.trim() && (
                <div className="search-results">
                  {matches.length ? (
                    matches.map((m) => (
                      <button
                        key={m.name}
                        onClick={() => {
                          setPage(m.name);
                          setQuery("");
                        }}
                      >
                        {m.name}
                      </button>
                    ))
                  ) : (
                    <p>No matching sections</p>
                  )}
                </div>
              )}
            </div>
            <button
              className="icon-button"
              aria-label="Refresh local state"
              disabled={busy}
              onClick={() => void refresh()}
            >
              <Icon name="refresh" />
            </button>
          </div>
        </header>
        <div className="content">
          {error && (
            <div role="alert" className="error">
              {error} <button onClick={() => void refresh()}>Retry</button>
            </div>
          )}
          {!data && !error ? (
            <div role="status" className="panel">
              Loading local workspace…
            </div>
          ) : (
            data && (
              <>
                {page === "Overview" ? (
                  <>
                    <div className="page-head">
                      <div>
                        <span className="eyebrow">
                          YOUR DEVELOPMENT WORKSPACE
                        </span>
                        <h1>Overview</h1>
                        <p>One place for your development environment.</p>
                      </div>
                      <span className="tag">Foundation · v{data.version}</span>
                    </div>
                    <section className="hero" data-smoke="dashboard">
                      <div>
                        <span className="eyebrow">LOCAL CONTROL CENTER</span>
                        <h2>Build with confidence.</h2>
                        <p>
                          DevUnison is establishing its secure, local-first
                          foundation. Runtime setup, dependency management and
                          project execution will arrive in verified phases.
                        </p>
                        <button
                          className="primary"
                          onClick={() => setPage("Compatibility")}
                        >
                          Inspect this system <span>→</span>
                        </button>
                      </div>
                      <div className="hero-graphic" aria-hidden="true">
                        <div className="orbit orbit-a" />
                        <div className="orbit orbit-b" />
                        <div className="orbit-core">
                          <Icon name="code" />
                        </div>
                      </div>
                    </section>
                    <div className="stats">
                      <div className="panel stat">
                        <span>Host platform</span>
                        <strong>
                          {data.platform.os === "windows"
                            ? "Windows"
                            : data.platform.os}
                        </strong>
                        <small>
                          {data.platform.architecture} ·{" "}
                          {data.platform.native_adapter
                            ? "Native adapter"
                            : "Generic facts only"}
                        </small>
                      </div>
                      <div className="panel stat">
                        <span>Logical processors</span>
                        <strong>
                          {data.platform.logical_processors ?? "Unknown"}
                        </strong>
                        <small>Read-only host query</small>
                      </div>
                      <div className="panel stat">
                        <span>Installed memory</span>
                        <strong>
                          {formatMemory(data.platform.total_memory_bytes)}
                        </strong>
                        <small>Native memory query</small>
                      </div>
                      <div className="panel stat">
                        <span>Local database</span>
                        <strong>Schema {data.schema_version}</strong>
                        <small>SQLite · local storage</small>
                      </div>
                    </div>
                    <div className="two-cols">
                      <section className="panel">
                        <div className="section-title">
                          <h2>Available now</h2>
                          <span className="tag subtle">Phase 05</span>
                        </div>
                        <div className="feature-list">
                          {[
                            {
                              name: "Compatibility" as Page,
                              icon: "monitor",
                              desc: "Hardware inventory and requirement checks",
                            },
                            {
                              name: "Activity" as Page,
                              icon: "activity",
                              desc: "Local application events",
                            },
                            {
                              name: "Settings" as Page,
                              icon: "settings",
                              desc: "Persistent appearance preference",
                            },
                          ].map((x) => (
                            <button
                              key={x.name}
                              onClick={() => setPage(x.name)}
                            >
                              <div className="feature-icon">
                                <Icon name={x.icon} />
                              </div>
                              <div>
                                <strong>{x.name}</strong>
                                <small>{x.desc}</small>
                              </div>
                              <span>→</span>
                            </button>
                          ))}
                        </div>
                      </section>
                      <section className="panel">
                        <div className="section-title">
                          <h2>Recent activity</h2>
                          <button
                            className="link"
                            onClick={() => setPage("Activity")}
                          >
                            View all
                          </button>
                        </div>
                        <Activity
                          data={{ ...data, events: data.events.slice(0, 4) }}
                        />
                      </section>
                    </div>
                  </>
                ) : (
                  <>
                    <div className="page-head">
                      <div>
                        <span className="eyebrow">
                          DEVUNISON /{" "}
                          {selected.phase <= 5 ? "WORKSPACE" : "ROADMAP"}
                        </span>
                        <h1>{page}</h1>
                        <p>{selected.description}</p>
                      </div>
                    </div>
                    {page === "Technology catalog" ? (
                      <TechnologyCatalog />
                    ) : page === "Settings" ? (
                      <section className="panel">
                        <h2>Appearance</h2>
                        <p className="muted">
                          Choose a theme. Changes are saved locally in SQLite.
                        </p>
                        <div
                          role="group"
                          aria-label="Appearance theme"
                          className="theme-buttons"
                        >
                          {(["system", "light", "dark"] as Theme[]).map((t) => (
                            <button
                              key={t}
                              disabled={busy}
                              aria-pressed={data.theme === t}
                              className={
                                data.theme === t ? "theme chosen" : "theme"
                              }
                              onClick={() => void changeTheme(t)}
                            >
                              {t}
                            </button>
                          ))}
                        </div>
                        <p className="muted">
                          No account, telemetry or credential storage is used by
                          this foundation.
                        </p>
                      </section>
                    ) : page === "Activity" ? (
                      <section className="panel">
                        <div className="section-title">
                          <h2>Local event log</h2>
                          <button
                            className="link"
                            disabled={busy}
                            onClick={() => void refresh()}
                          >
                            Refresh
                          </button>
                        </div>
                        <Activity data={data} />
                      </section>
                    ) : page === "Dependencies" ? (
                      <Dependencies mode="dependencies" />
                    ) : page === "Environment setup" ? (
                      <Dependencies mode="setup" />
                    ) : page === "Compatibility" ? (
                      <Compatibility />
                    ) : (
                      <section className="panel planned">
                        <div className="feature-icon">
                          <Icon name={selected.icon} />
                        </div>
                        <h2>
                          Planned for Phase{" "}
                          {String(selected.phase).padStart(2, "0")}
                        </h2>
                        <p>{selected.description}</p>
                        <p className="muted">
                          This module is not implemented yet. No installation,
                          service changes or database operations are available
                          from this screen.
                        </p>
                        <button
                          className="secondary"
                          onClick={() => setPage("Overview")}
                        >
                          Back to overview
                        </button>
                      </section>
                    )}
                  </>
                )}
              </>
            )
          )}
        </div>
        {toast && (
          <div className="toast" role="status">
            {toast}
          </div>
        )}
      </main>
    </div>
  );
}
createRoot(document.getElementById("root")!).render(<App />);
