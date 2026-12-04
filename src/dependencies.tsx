import ProjectOverview from "./dependency-overview";
import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { readableError } from "./ui-model";
type Summary = {
  generation: number;
  root: string | null;
  root_files: string[];
  frameworks: string[];
  inventory_ready: boolean;
  native_architecture: string | null;
  service_scan_complete: boolean;
  service_candidates: number;
  inventory_ms: number | null;
  analysis_ms: number | null;
  candidates: number;
  installed: number;
  lock_installed: number;
  lock_installed_partial: boolean;
  probes: {
    tool: string;
    path: string;
    sha256: string;
    status: string;
    version: string | null;
    extensions: string[];
    extension_versions: Record<string, string>;
    mode: string;
    elapsed_ms: number;
  }[];
  resolution: {
    status: string;
    manager: string;
    manager_version: string | null;
    workspace_count: number;
    workspace_sha256: string | null;
    manifest_sha256: string;
    lock_sha256: string;
    runtime_sha256: string;
    manager_sha256?: string | null;
    metadata_sha256?: string | null;
    metadata_count?: number;
    native_edges?: { from: string; to: string }[];
    elapsed_ms: number;
    explanation: string;
  } | null;
  files: number;
  requirements: number;
  locked: number;
  edges: number;
  issues: number;
  checks: number;
  steps: number;
  instructions: {
    module: string;
    action: string;
    command: string;
    caution: string;
  }[];
  truncated: boolean;
  executable: boolean;
};
type Table =
  | "candidates"
  | "files"
  | "installed"
  | "lock_installed"
  | "requirements"
  | "locked"
  | "edges"
  | "issues"
  | "checks"
  | "steps";
type Row = Record<string, unknown>;
type Page = { generation: number; total: number; rows: Row[] };
type Target = {
  id: string;
  category: string;
  language: string;
  name: string;
  tools: string[];
  provider: string | null;
  framework_provider: string | null;
  profile: string | null;
  notes: string;
};
type Plan = { checks: Row[]; steps: Row[]; issues: Row[]; executable: boolean };
type ReleaseCache = {
  status: string;
  snapshot: {
    releases: {
      version: string;
      channel: string;
      requirements?: Record<string, string>;
    }[];
  } | null;
};
type Hardware = {
  hardware: {
    volumes: { id: string; free_bytes: number; caller_verified: boolean }[];
  };
  profiles: { id: string; name: string; scope: string }[];
};
type HardwareAssessment = {
  status: string;
  alternative: string;
  checks: {
    label: string;
    status: string;
    actual: string;
    requirement: string;
    basis: string;
  }[];
};
const headings: Record<Table, string> = {
  candidates: "Detected tool candidates",
  files: "Inspected files",
  requirements: "Declared requirements",
  installed: "Installed package evidence",
  lock_installed: "Locked vs installed metadata",
  locked: "Locked package inventory",
  edges: "Lock dependency edges",
  issues: "Review and conflicts",
  checks: "Runtime and tool checks",
  steps: "Installation plan preview",
};
const columns: Record<Table, [string, string][]> = {
  candidates: [
    ["tool", "Tool"],
    ["version", "Metadata version"],
    ["architecture", "Architecture"],
    ["path", "Location"],
    ["evidence", "Evidence"],
  ],
  files: [
    ["path", "Manifest"],
    ["status", "Read status"],
    ["format", "Format"],
    ["bytes", "Bytes"],
  ],
  requirements: [
    ["module", "Module"],
    ["ecosystem", "Ecosystem"],
    ["kind", "Type"],
    ["name", "Dependency"],
    ["constraint", "Constraint"],
    ["source", "Source"],
    ["conditional", "Conditional"],
  ],
  installed: [
    ["module", "Module"],
    ["ecosystem", "Ecosystem"],
    ["name", "Package"],
    ["constraint", "Declared"],
    ["version", "Observed"],
    ["status", "Evidence status"],
    ["evidence", "Source"],
  ],
  lock_installed: [
    ["source", "Lockfile"],
    ["name", "Package"],
    ["locator", "Location / entry"],
    ["locked_version", "Locked"],
    ["observed_version", "Observed"],
    ["status", "Evidence"],
  ],
  locked: [
    ["module", "Module"],
    ["name", "Package"],
    ["version", "Locked version"],
    ["source", "Lockfile"],
    ["locator", "Entry"],
    ["dependencies", "Declared edges"],
  ],
  edges: [
    ["source", "Lockfile"],
    ["from", "From entry"],
    ["dependency", "Dependency"],
    ["candidate", "Candidate entry"],
    ["status", "Evidence"],
  ],
  issues: [
    ["severity", "Severity"],
    ["module", "Module"],
    ["code", "Code"],
    ["message", "Review item"],
  ],
  checks: [
    ["module", "Module"],
    ["tool", "Tool"],
    ["requirement", "Requirement"],
    ["status", "Status"],
    ["candidate_count", "Candidates"],
    ["explanation", "Evidence"],
  ],
  steps: [
    ["module", "Module"],
    ["manager", "Manager"],
    ["action", "Action"],
    ["lock_policy", "Lock policy"],
    ["preview", "Future command (not executed)"],
    ["risk", "Risk / approval"],
  ],
};
const value = (v: unknown) =>
  v === null || v === undefined
    ? "Unknown"
    : Array.isArray(v)
      ? v.join(", ")
      : typeof v === "boolean"
        ? v
          ? "Yes"
          : "No"
        : String(v);
const tableStatus = (s: string) =>
  [
    "blocker",
    "error",
    "metadata_mismatch",
    "installed_metadata_mismatch",
    "malformed",
  ].includes(s)
    ? "incompatible"
    : [
          "review",
          "not_found",
          "architecture_review",
          "conditional_review",
          "probe_mismatch",
          "probe_not_loaded",
          "not_observed",
          "recognized_partial",
          "unverified",
        ].includes(s)
      ? "limited"
      : [
            "parsed",
            "metadata_match",
            "detected",
            "unique_candidate",
            "exact_lock_reference",
            "probe_match",
            "installed_metadata_match",
            "verified",
            "native_dry_run_passed",
            "native_pnpm_frozen_lock_passed",
          ].includes(s)
        ? "compatible"
        : "unknown";
const label = (x: unknown) => value(x).replaceAll("_", " ");
function Rows({
  table,
  rows,
  action,
}: {
  table: Table;
  rows: Row[];
  action?: (row: Row) => React.ReactNode;
}) {
  return (
    <div className="deps-table-wrap">
      <table className="deps-table">
        <thead>
          <tr>
            {columns[table].map(([id, title]) => (
              <th key={id}>{title}</th>
            ))}
            {action && <th>Approved diagnostic</th>}
          </tr>
        </thead>
        <tbody>
          {rows.map((r, i) => (
            <tr key={i}>
              {columns[table].map(([id]) => (
                <td key={id}>
                  {["status", "severity"].includes(id) ? (
                    <span
                      className={"compat-status " + tableStatus(value(r[id]))}
                    >
                      {label(r[id])}
                    </span>
                  ) : (
                    value(r[id])
                  )}
                </td>
              ))}
              {action && <td>{action(r)}</td>}
            </tr>
          ))}
        </tbody>
      </table>
      {!rows.length && (
        <p className="muted deps-empty">No results in this view.</p>
      )}
    </div>
  );
}
function Paged({
  summary,
  mode,
  run,
  working,
}: {
  summary: Summary;
  mode: "dependencies" | "setup";
  run: (command: string, args: Record<string, unknown>) => void;
  working: boolean;
}) {
  const tabs: Table[] =
    mode === "dependencies"
      ? [
          "candidates",
          "files",
          "requirements",
          "installed",
          "lock_installed",
          "locked",
          "edges",
          "issues",
        ]
      : ["checks", "steps", "issues"];
  const [table, setTable] = useState<Table>(
      mode === "dependencies" ? "requirements" : "checks",
    ),
    [query, setQuery] = useState(""),
    [search, setSearch] = useState(""),
    [offset, setOffset] = useState(0),
    [page, setPage] = useState<Page | null>(null),
    [busy, setBusy] = useState(false),
    [error, setError] = useState("");
  const limit = 40;
  useEffect(() => {
    let active = true;
    setBusy(true);
    setError("");
    setPage(null);
    invoke<Page>("dependency_page", {
      table,
      generation: summary.generation,
      offset,
      limit,
      search,
    })
      .then((x) => {
        if (active) setPage(x);
      })
      .catch((e) => {
        if (active) setError(readableError(e));
      })
      .finally(() => {
        if (active) setBusy(false);
      });
    return () => {
      active = false;
    };
  }, [summary.generation, table, offset, search]);
  return (
    <section className="panel deps-panel" data-deps="report">
      <div className="deps-tabs" role="group" aria-label="Dependency views">
        {tabs.map((t) => (
          <button
            key={t}
            className={t === table ? "secondary deps-active" : "secondary"}
            onClick={() => {
              setTable(t);
              setOffset(0);
              setSearch("");
              setQuery("");
            }}
          >
            {headings[t]}
          </button>
        ))}
      </div>
      <div className="section-title">
        <h2>{headings[table]}</h2>
        <small className="muted">
          {page ? String(page.total) + " rows" : "—"}
        </small>
      </div>
      {table === "edges" && (
        <p className="muted">
          Edges reflect declared lock references. Exact lock identities and
          unique candidates are not proof of an effective runtime resolution;
          ambiguous versions remain unresolved.
        </p>
      )}
      {table === "lock_installed" && (
        <p className="muted">
          npm and Composer transitive lock metadata only. No package code or
          payload checked.{" "}
          {summary.lock_installed_partial
            ? "Some entries were outside scan limits or unsupported."
            : ""}{" "}
          A missing optional dependency is not an installation failure.
        </p>
      )}
      {table === "locked" && (
        <p className="muted">
          Lockfile records are not proof that packages are installed. Duplicate
          versions remain separate.
        </p>
      )}
      {table === "candidates" && (
        <p className="muted">
          Discovery uses read-only executable, wrapper and SDK metadata.
          Explicitly approved diagnostics appear separately; not found does not
          mean absent everywhere.
        </p>
      )}
      <form
        className="deps-search"
        onSubmit={(e) => {
          e.preventDefault();
          setOffset(0);
          setSearch(query);
        }}
      >
        <label className="sr-only" htmlFor="deps-search">
          Filter this view
        </label>
        <input
          id="deps-search"
          maxLength={100}
          placeholder="Filter by name, source, status…"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
        />
        <button className="secondary" type="submit">
          Filter
        </button>
      </form>
      {busy && (
        <p role="status" className="muted">
          Loading bounded page…
        </p>
      )}
      {error && (
        <p role="alert" className="muted">
          {error}
        </p>
      )}
      {page && (
        <>
          <Rows
            table={table}
            rows={page.rows}
            action={
              table === "candidates"
                ? (r) => {
                    const tool = String(r.tool),
                      path = String(r.path);
                    const allowed =
                      [
                        "node",
                        "php",
                        "python",
                        "rustc",
                        "go",
                        "dotnet",
                        "java",
                        "bun",
                      ].includes(tool) &&
                      r.wrapper === false &&
                      path.toLowerCase().endsWith(".exe");
                    if (!allowed) return <small>Passive evidence only</small>;
                    const args = { generation: summary.generation, path, tool };
                    return (
                      <div className="deps-actions">
                        <button
                          className="secondary"
                          disabled={working}
                          onClick={() =>
                            run("dependency_probe_candidate", {
                              ...args,
                              mode: "clean",
                            })
                          }
                        >
                          Verify version
                        </button>
                        {tool === "php" && (
                          <button
                            className="secondary"
                            disabled={working}
                            onClick={() =>
                              run("dependency_probe_candidate", {
                                ...args,
                                mode: "configured",
                              })
                            }
                          >
                            Verify configured PHP
                          </button>
                        )}
                        {tool === "php" &&
                          summary.root_files.includes("composer.lock") && (
                            <button
                              className="secondary"
                              disabled={working}
                              onClick={() =>
                                run("dependency_validate_composer", {
                                  generation: summary.generation,
                                  path,
                                })
                              }
                            >
                              Validate Composer lock
                            </button>
                          )}
                        {tool === "python" && summary.root && (
                          <button
                            className="secondary"
                            disabled={working}
                            onClick={() =>
                              run("dependency_validate_python", {
                                generation: summary.generation,
                                path,
                              })
                            }
                          >
                            Check .venv package metadata
                          </button>
                        )}
                        {tool === "node" &&
                          summary.root_files.includes("yarn.lock") && (
                            <button
                              className="secondary"
                              disabled={working}
                              onClick={() =>
                                run("dependency_validate_yarn", {
                                  generation: summary.generation,
                                  path,
                                })
                              }
                            >
                              Validate Yarn v4 lock offline
                            </button>
                          )}
                        {tool === "node" && summary.root && (
                          <button
                            className="secondary"
                            disabled={working}
                            onClick={() =>
                              run("dependency_validate_pnpm", {
                                generation: summary.generation,
                                path,
                              })
                            }
                          >
                            Validate pnpm v9 lock offline
                          </button>
                        )}
                        {tool === "node" && summary.root && (
                          <button
                            className="secondary"
                            disabled={working}
                            onClick={() =>
                              run("dependency_resolve_npm", {
                                generation: summary.generation,
                                path,
                              })
                            }
                          >
                            Validate npm lock offline
                          </button>
                        )}
                      </div>
                    );
                  }
                : undefined
            }
          />
          <div className="section-title deps-pagination">
            <small>
              {page.total ? offset + 1 : 0}–
              {Math.min(offset + limit, page.total)} of {page.total}
            </small>
            <div>
              <button
                className="secondary"
                disabled={!offset}
                onClick={() => setOffset(Math.max(0, offset - limit))}
              >
                Previous
              </button>
              <button
                className="secondary"
                disabled={offset + limit >= page.total}
                onClick={() => setOffset(offset + limit)}
              >
                Next
              </button>
            </div>
          </div>
        </>
      )}
    </section>
  );
}
function Wizard({ refreshSummary }: { refreshSummary: () => void }) {
  const [targets, setTargets] = useState<Target[]>([]),
    [category, setCategory] = useState(""),
    [language, setLanguage] = useState(""),
    [targetId, setTargetId] = useState(""),
    [cache, setCache] = useState<ReleaseCache | null>(null),
    [version, setVersion] = useState(""),
    [frameworkVersion, setFrameworkVersion] = useState(""),
    [frameworkCache, setFrameworkCache] = useState<ReleaseCache | null>(null),
    [plan, setPlan] = useState<Plan | null>(null),
    [busy, setBusy] = useState(false),
    [error, setError] = useState(""),
    [hardware, setHardware] = useState<Hardware | null>(null),
    [volume, setVolume] = useState(""),
    [ha, setHa] = useState<HardwareAssessment | null>(null),
    [hwBusy, setHwBusy] = useState(false);
  const categories = [...new Set(targets.map((t) => t.category))],
    languages = [
      ...new Set(
        targets.filter((t) => t.category === category).map((t) => t.language),
      ),
    ],
    choices = targets.filter(
      (t) => t.category === category && t.language === language,
    ),
    target = choices.find((t) => t.id === targetId);
  useEffect(() => {
    let active = true;
    invoke<Target[]>("dependency_targets")
      .then((t) => {
        if (active) {
          setTargets(t);
          if (t[0]) {
            setCategory(t[0].category);
            setLanguage(t[0].language);
            setTargetId(t[0].id);
          }
        }
      })
      .catch((e) => {
        if (active) setError(readableError(e));
      });
    return () => {
      active = false;
    };
  }, []);
  useEffect(() => {
    let active = true;
    setCache(null);
    setFrameworkCache(null);
    setFrameworkVersion("");
    setVersion("");
    setPlan(null);
    setHa(null);
    setError("");
    if (target?.provider) {
      invoke<ReleaseCache>("catalog_versions", {
        provider: target.provider,
        refresh: false,
        offline: false,
      })
        .then((v) => {
          if (active) {
            setCache(v);
            setVersion(
              v.snapshot?.releases.find(
                (r) => r.channel === "stable" || r.channel === "lts",
              )?.version ?? "",
            );
          }
        })
        .catch(() => {
          if (active) setError("Runtime version metadata unavailable.");
        });
    }
    if (target?.framework_provider) {
      invoke<ReleaseCache>("catalog_versions", {
        provider: target.framework_provider,
        refresh: false,
        offline: false,
      })
        .then((v) => {
          if (active) {
            setFrameworkCache(v);
            setFrameworkVersion(
              v.snapshot?.releases.find(
                (r) => r.channel === "stable" || r.channel === "lts",
              )?.version ?? "",
            );
          }
        })
        .catch(() => {
          if (active) setError("Framework version metadata unavailable.");
        });
    }
    return () => {
      active = false;
    };
  }, [target?.id, target?.provider, target?.framework_provider]);
  function chooseCategory(c: string) {
    setCategory(c);
    const t = targets.find((t) => t.category === c);
    setLanguage(t?.language ?? "");
    setTargetId(t?.id ?? "");
  }
  function chooseLanguage(l: string) {
    setLanguage(l);
    setTargetId(
      targets.find((t) => t.category === category && t.language === l)?.id ??
        "",
    );
  }
  async function build() {
    if (!target) return;
    setBusy(true);
    setError("");
    setPlan(null);
    try {
      setPlan(
        await invoke<Plan>("dependency_preset", {
          target: target.id,
          version: version || null,
          frameworkVersion: frameworkVersion || null,
        }),
      );
      refreshSummary();
    } catch (e) {
      setError(readableError(e));
    } finally {
      setBusy(false);
    }
  }
  async function checkHardware() {
    if (!target?.profile) return;
    setHwBusy(true);
    setError("");
    setHa(null);
    try {
      const h = await invoke<Hardware>("hardware_scan", { refresh: false });
      setHardware(h);
      const p = await invoke<HardwareAssessment>("compatibility_assess", {
        profileId: target.profile,
        volume: volume || null,
        extraMib: 0,
      });
      setHa(p);
    } catch (e) {
      setError(readableError(e));
    } finally {
      setHwBusy(false);
    }
  }
  return (
    <section className="panel deps-panel" data-deps="wizard">
      <h2>Plan a new development project</h2>
      <p className="muted">
        Choose a development target, inspect local runtime candidates and
        optionally compare a reviewed hardware profile. No project or
        installation is created yet.
      </p>
      <div className="compat-controls deps-wizard-controls">
        <label>
          What are you building?
          <select
            value={category}
            disabled={busy || hwBusy}
            onChange={(e) => chooseCategory(e.target.value)}
          >
            {categories.map((c) => (
              <option key={c}>{c}</option>
            ))}
          </select>
        </label>
        <label>
          Programming language
          <select
            value={language}
            disabled={busy || hwBusy}
            onChange={(e) => chooseLanguage(e.target.value)}
          >
            {languages.map((l) => (
              <option key={l}>{l}</option>
            ))}
          </select>
        </label>
        <label>
          Framework or tool
          <select
            value={targetId}
            disabled={busy || hwBusy}
            onChange={(e) => setTargetId(e.target.value)}
          >
            {choices.map((t) => (
              <option key={t.id} value={t.id}>
                {t.name}
              </option>
            ))}
          </select>
        </label>
        {target?.framework_provider && (
          <label>
            Framework release
            <select
              disabled={busy || hwBusy}
              value={frameworkVersion}
              onChange={(e) => {
                setFrameworkVersion(e.target.value);
                setPlan(null);
              }}
            >
              <option value="">No version selected</option>
              {[
                ...new Set(
                  frameworkCache?.snapshot?.releases
                    .filter((r) => ["stable", "lts"].includes(r.channel))
                    .map((r) => r.version) ?? [],
                ),
              ].map((v) => (
                <option key={v}>{v}</option>
              ))}
            </select>
          </label>
        )}
        {target?.provider && (
          <label>
            Runtime version (optional)
            <select
              value={version}
              disabled={busy || hwBusy}
              onChange={(e) => {
                setVersion(e.target.value);
                setPlan(null);
              }}
            >
              <option value="">No version selected</option>
              {[
                ...new Set(
                  cache?.snapshot?.releases.map((r) => r.version) ?? [],
                ),
              ].map((v) => (
                <option key={v}>{v}</option>
              ))}
            </select>
          </label>
        )}
      </div>
      {target && (
        <>
          <p>
            <strong>Prerequisites:</strong> {target.tools.join(", ")}
          </p>
          <p className="muted">{target.notes}</p>
        </>
      )}
      {target?.provider && (
        <p className="muted">
          Runtime versions from official catalog sources (
          {cache?.status ?? "not loaded"}). This is the runtime/SDK version, not
          a framework release. Cached results remain available if the source
          cannot be reached.
        </p>
      )}
      <div className="deps-actions">
        <button
          className="primary"
          disabled={busy || !target}
          onClick={() => void build()}
        >
          {busy ? "Analyzing…" : "Check requirements"}
        </button>
        {target?.profile && (
          <button
            className="secondary"
            disabled={hwBusy}
            onClick={() => void checkHardware()}
          >
            {hwBusy ? "Checking…" : "Check reference hardware profile"}
          </button>
        )}
      </div>
      {hardware && target?.profile && (
        <div className="compat-controls">
          <label>
            Reference installation volume
            <select
              value={volume}
              onChange={(e) => {
                setVolume(e.target.value);
                setHa(null);
              }}
            >
              <option value="">No volume selected</option>
              {hardware.hardware.volumes.map((v) => (
                <option key={v.id} value={v.id}>
                  {v.id} — {(v.free_bytes / 1073741824).toFixed(2)} GiB
                  available
                </option>
              ))}
            </select>
          </label>
        </div>
      )}
      {ha && (
        <div className="deps-reference">
          <h3>Reference hardware assessment: {label(ha.status)}</h3>
          <p className="muted">
            Profile scope:{" "}
            {hardware?.profiles.find((p) => p.id === target?.profile)?.scope ??
              "Unknown"}
            . This does not establish exact selected runtime/workload
            compatibility.
          </p>
          {ha.checks.map((c, i) => (
            <div className="compat-check" key={i}>
              <strong>{c.label}</strong>
              <p>
                {c.actual} / {c.requirement} — {label(c.status)}
              </p>
              <small>{c.basis}</small>
            </div>
          ))}
          <p className="muted">{ha.alternative}</p>
        </div>
      )}
      {error && <p role="alert">{error}</p>}
      {plan && (
        <div data-deps="preset">
          <h3>Read-only plan — review required</h3>
          {plan.issues.map((r, i) => (
            <p role={r.severity === "blocker" ? "alert" : undefined} key={i}>
              {String(r.severity)}: {String(r.message)}
            </p>
          ))}
          <Rows table="checks" rows={plan.checks} />
          <Rows table="steps" rows={plan.steps} />
        </div>
      )}
    </section>
  );
}
export default function Dependencies({
  mode,
}: {
  mode: "dependencies" | "setup";
}) {
  const [summary, setSummary] = useState<Summary | null>(null),
    [busy, setBusy] = useState(false),
    [error, setError] = useState("");
  async function load(command: string, args: Record<string, unknown> = {}) {
    setBusy(true);
    setError("");
    try {
      setSummary(await invoke<Summary>(command, args));
    } catch (e) {
      setError(readableError(e));
    } finally {
      setBusy(false);
    }
  }
  useEffect(() => {
    void load("dependency_scan_host", { refresh: false });
  }, []);
  if (mode === "setup")
    return (
      <div className="deps-layout" data-deps="root">
        <Wizard refreshSummary={() => void load("dependency_state")} />
      </div>
    );
  return (
    <div className="deps-layout" data-deps="root">
      <section className="panel deps-panel">
        <div className="section-title">
          <div>
            <h2>Set up an existing project</h2>
            <p className="muted">
              Choose the folder containing your project files to see what it
              needs. Read-only analysis uses the native folder picker; no
              scripts, installs, downloads or lockfile writes.
            </p>
          </div>
        </div>
        <div className="deps-actions">
          <button
            className="primary"
            disabled={busy}
            onClick={() => void load("dependency_open_project")}
          >
            Select project folder
          </button>
          <button
            className="secondary"
            disabled={busy}
            onClick={() => void load("dependency_scan_host", { refresh: true })}
          >
            Rescan tools
          </button>
          {summary?.root && (
            <>
              <button
                className="secondary"
                disabled={busy}
                onClick={() => void load("dependency_rescan_project")}
              >
                Rescan project
              </button>
              <button
                className="secondary"
                disabled={busy}
                onClick={() => void load("dependency_clear_project")}
              >
                Clear project
              </button>
            </>
          )}
        </div>
        {busy && (
          <p role="status" className="muted">
            Inspecting local metadata…
          </p>
        )}
        {error && <p role="alert">{error}</p>}
        {summary && summary.root && (
          <>
            <p className="catalog-url">
              {summary.root ?? "No project selected"}
            </p>
            <details>
              <summary>Technical scan summary</summary>
              <div className="deps-metrics">
                {[
                  ["Tool candidates", summary.candidates],
                  ["Manifest files", summary.files],
                  ["Requirements", summary.requirements],
                  ["Installed evidence", summary.installed],
                  ["Locked vs installed", summary.lock_installed],
                  ["Locked records", summary.locked],
                  ["Edges", summary.edges],
                  ["Review items", summary.issues],
                ].map(([label, n]) => (
                  <div key={label}>
                    <small>{label}</small>
                    <strong>{n}</strong>
                  </div>
                ))}
              </div>
              <p className="muted">
                Native architecture: {summary.native_architecture ?? "Unknown"}{" "}
                · Inventory: {summary.inventory_ms ?? "—"} ms · Project:{" "}
                {summary.analysis_ms ?? "—"} ms
              </p>
              {summary.frameworks.length > 0 && (
                <p>Detected frameworks: {summary.frameworks.join(", ")}</p>
              )}
              {summary.truncated && (
                <p role="alert">
                  Scan reached a bound. Narrow the selected workspace; results
                  are partial.
                </p>
              )}
              <p className="muted">
                Windows service candidates: {summary.service_candidates} (
                {summary.service_scan_complete
                  ? "bounded name scan completed"
                  : "scan incomplete or unavailable"}
                ). Service registrations are not runtime readiness.
                Depth-limited local scan; excluded caches, generated folders and
                linked paths. Private registry configuration and environment
                files are not read. Package graph is not an installed-package or
                resolved-version guarantee.
              </p>
            </details>
          </>
        )}
      </section>
      {summary?.root && (
        <ProjectOverview
          key={summary.generation}
          summary={summary}
          busy={busy}
          run={(command, args) => void load(command, args)}
        />
      )}
      {summary && summary.probes.length > 0 && (
        <section className="panel deps-panel">
          <h2>Approved runtime diagnostics</h2>
          <p className="muted">
            Evidence for specific executable fingerprints and probe
            environments, not the project's active runtime. Rescanning clears
            runtime evidence.
          </p>
          <div className="deps-table-wrap">
            <table className="deps-table">
              <thead>
                <tr>
                  <th>Tool / mode</th>
                  <th>Version / status</th>
                  <th>Executable fingerprint</th>
                  <th>Loaded extensions</th>
                </tr>
              </thead>
              <tbody>
                {summary.probes.map((p, i) => (
                  <tr key={i}>
                    <td>
                      {p.tool} / {p.mode}
                    </td>
                    <td>
                      {p.version ?? "Unknown"} · {label(p.status)} ·{" "}
                      {p.elapsed_ms} ms
                    </td>
                    <td>
                      {p.path}
                      <br />
                      <code>{p.sha256}</code>
                    </td>
                    <td>
                      {p.extensions.length > 0 ? (
                        <details>
                          <summary>{p.extensions.length} modules</summary>
                          {p.extensions
                            .map((n) =>
                              p.extension_versions[n]
                                ? n + " " + p.extension_versions[n]
                                : n,
                            )
                            .join(", ")}
                        </details>
                      ) : (
                        "—"
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>
      )}
      {summary?.resolution && (
        <section className="panel deps-panel">
          <h2>Native {summary.resolution.manager} snapshot evidence</h2>
          <p>
            <strong>{label(summary.resolution.status)}</strong> ·{" "}
            {summary.resolution.elapsed_ms} ms · {summary.resolution.manager}{" "}
            {summary.resolution.manager_version ?? "Unknown"} ·{" "}
            {summary.resolution.workspace_count} workspace manifests
          </p>
          <p>{summary.resolution.explanation}</p>
          <p className="muted">
            Evidence is tied to the captured manifest, lock or distribution
            metadata fingerprints. Rescan after any project change.
          </p>
          {(summary.resolution.native_edges?.length ?? 0) > 0 && (
            <details>
              <summary>
                Native module graph ({summary.resolution.native_edges?.length}{" "}
                edges)
              </summary>
              <div className="deps-table-wrap">
                <table className="deps-table">
                  <thead>
                    <tr>
                      <th>From module</th>
                      <th>Required module</th>
                    </tr>
                  </thead>
                  <tbody>
                    {summary.resolution.native_edges?.map((e, i) => (
                      <tr key={i}>
                        <td>{e.from}</td>
                        <td>{e.to}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </details>
          )}
          <details>
            <summary>Snapshot fingerprints</summary>
            {summary.resolution.manager_sha256 && (
              <p>
                Manager: <code>{summary.resolution.manager_sha256}</code>
              </p>
            )}
            {summary.resolution.metadata_sha256 && (
              <p>
                Metadata ({summary.resolution.metadata_count ?? 0}{" "}
                distributions):{" "}
                <code>{summary.resolution.metadata_sha256}</code>
              </p>
            )}
            {summary.resolution.workspace_sha256 && (
              <p>
                Workspace aggregate:{" "}
                <code>{summary.resolution.workspace_sha256}</code>
              </p>
            )}
            {summary.resolution.manifest_sha256 && (
              <p>
                Manifest: <code>{summary.resolution.manifest_sha256}</code>
              </p>
            )}
            {summary.resolution.lock_sha256 && (
              <p>
                Lock: <code>{summary.resolution.lock_sha256}</code>
              </p>
            )}
            <p>
              Runtime: <code>{summary.resolution.runtime_sha256}</code>
            </p>
          </details>
        </section>
      )}

      {summary && summary.root && (
        <details className="panel deps-panel">
          <summary>
            Advanced details — tools, files and dependency graph
          </summary>
          <Paged
            key={mode + ":" + summary.generation}
            summary={summary}
            mode={mode}
            run={(command, args) => void load(command, args)}
            working={busy}
          />
        </details>
      )}
    </div>
  );
}
