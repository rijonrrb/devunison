import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  packageOverview,
  statusLabel,
  nextAction,
  verificationActions,
  verificationCandidates,
  type EvidenceRow,
} from "./dependency-overview-model";
type Summary = {
  generation: number;
  root: string | null;
  root_files: string[];
  frameworks: string[];
  truncated: boolean;
  requirements: number;
  installed: number;
  checks: number;
  steps: number;
  instructions: {
    module: string;
    action: string;
    command: string;
    caution: string;
  }[];
  issues: number;
  candidates: number;
};
type Data = {
  checks: EvidenceRow[];
  requirements: EvidenceRow[];
  installed: EvidenceRow[];
  steps: EvidenceRow[];
  issues: EvidenceRow[];
  candidates: EvidenceRow[];
  partial: boolean;
};
const tables = [
  "checks",
  "requirements",
  "installed",
  "steps",
  "issues",
  "candidates",
] as const;
const show = (x: unknown) =>
  typeof x === "string" && x !== "." ? x : x === "." ? "Project root" : "—";

function VerifyTools({
  tool,
  candidates,
  files,
  generation,
  busy,
  run,
}: {
  tool: unknown;
  candidates: EvidenceRow[];
  files: string[];
  generation: number;
  busy: boolean;
  run: (command: string, args: Record<string, unknown>) => void;
}) {
  const choices = verificationCandidates(tool, candidates);
  const [selected, setSelected] = useState("");
  const path = choices.length === 1 ? String(choices[0]?.path ?? "") : selected;
  const actions = verificationActions(String(tool), files);
  if (!choices.length && tool === "go" && files.includes("go.mod"))
    return (
      <button
        className="secondary"
        disabled={busy}
        onClick={() => run("dependency_validate_go", { generation, path: "" })}
      >
        Select Go SDK and verify graph
      </button>
    );
  if (!choices.length && tool === "bun" && files.includes("bun.lock"))
    return (
      <button
        className="secondary"
        disabled={busy}
        onClick={() => run("dependency_validate_bun", { generation, path: "" })}
      >
        Select Bun and verify lock
      </button>
    );
  if (!choices.length || !actions.length) return null;
  return (
    <div className="deps-actions">
      {choices.length > 1 && (
        <select
          aria-label={"Select " + String(tool) + " executable"}
          value={selected}
          disabled={busy}
          onChange={(e) => setSelected(e.target.value)}
        >
          <option value="">Choose executable</option>
          {choices.map((c) => (
            <option key={String(c.path)} value={String(c.path)}>
              {String(c.path)}
            </option>
          ))}
        </select>
      )}
      {actions.map((a) => (
        <button
          key={a.command + String(a.mode)}
          className="secondary"
          disabled={busy || !path || !choices.some((c) => c.path === path)}
          onClick={() =>
            run(
              a.command,
              a.mode
                ? { generation, path, tool, mode: a.mode }
                : { generation, path },
            )
          }
        >
          {a.label}
        </button>
      ))}
    </div>
  );
}

export default function ProjectOverview({
  summary,
  busy,
  run,
}: {
  summary: Summary;
  busy: boolean;
  run: (command: string, args: Record<string, unknown>) => void;
}) {
  const [data, setData] = useState<Data | null>(null),
    [error, setError] = useState(false);
  useEffect(() => {
    let active = true;
    setData(null);
    setError(false);
    Promise.all(
      tables.map(async (table) => {
        const p = await invoke<{
          total: number;
          rows: EvidenceRow[];
          generation: number;
        }>("dependency_page", {
          table,
          generation: summary.generation,
          offset: 0,
          limit: 100,
          search: "",
        });
        if (p.generation !== summary.generation) throw Error("stale");
        return { table, ...p };
      }),
    )
      .then((p) => {
        if (!active) return;
        const rows = Object.fromEntries(
          p.map((x) => [x.table, x.rows]),
        ) as Omit<Data, "partial">;
        setData({
          ...rows,
          partial: p.some((x) => x.total > x.rows.length) || summary.truncated,
        });
      })
      .catch(() => {
        if (active) setError(true);
      });
    return () => {
      active = false;
    };
  }, [summary.generation, summary.truncated]);
  if (error)
    return (
      <section className="panel deps-panel" role="alert">
        Could not load the setup overview. Rescan the project and try again.
      </section>
    );
  if (!data)
    return (
      <section className="panel deps-panel" role="status">
        Preparing your project setup guide…
      </section>
    );
  const packages = packageOverview(data.requirements, data.installed);
  return (
    <section className="panel deps-panel" data-deps="overview">
      <h2>Get this project ready</h2>
      <p>
        {summary.frameworks.length
          ? summary.frameworks.join(" · ")
          : "Framework not identified"}{" "}
        — Review the required tools and packages before running the project.
      </p>
      <div className="deps-next">
        <strong>Recommended next step</strong>
        <p>{nextAction(data.checks, data.issues, data.steps, data.partial)}</p>
      </div>
      {data.partial && (
        <p role="alert" className="muted">
          This overview shows the first 100 records per category or a bounded
          scan. Open Advanced details for the complete available evidence.
        </p>
      )}
      <h3>1. Required software</h3>
      <p className="muted">
        Install the runtime and package manager first. Found files are not proof
        of a working installation.
      </p>
      <div className="deps-table-wrap">
        <table className="deps-table">
          <thead>
            <tr>
              <th>Software</th>
              <th>Required version</th>
              <th>Found versions (metadata)</th>
              <th>Status</th>
            </tr>
          </thead>
          <tbody>
            {data.checks.map((r, i) => (
              <tr key={i}>
                <td>
                  <strong>{show(r.tool)}</strong>
                  <small className="muted"> · {show(r.module)}</small>
                </td>
                <td>{show(r.requirement)}</td>
                <td>
                  {[
                    ...new Set(
                      data.candidates
                        .filter(
                          (c) =>
                            c.tool === r.tool ||
                            (r.tool === "dotnet" && c.tool === "dotnet-sdk"),
                        )
                        .map((c) => c.version)
                        .filter((v) => typeof v === "string"),
                    ),
                  ].join(", ") || "Not verified"}
                </td>
                <td>
                  {statusLabel(r.status)}
                  <div className="muted">{show(r.explanation)}</div>
                  <VerifyTools
                    tool={r.tool}
                    candidates={data.candidates}
                    files={summary.root_files}
                    generation={summary.generation}
                    busy={busy}
                    run={run}
                  />
                </td>
              </tr>
            ))}
          </tbody>
        </table>
        {!data.checks.length && (
          <p className="deps-empty">
            No required software could be established from this scan.
          </p>
        )}
      </div>
      <h3>2. Project packages</h3>
      <p className="muted">
        These are normally installed together by the project's package manager,
        not one by one.
      </p>
      <div className="deps-table-wrap">
        <table className="deps-table">
          <thead>
            <tr>
              <th>Package</th>
              <th>Required</th>
              <th>Installed version observed</th>
              <th>Status</th>
            </tr>
          </thead>
          <tbody>
            {packages.map((r, i) => (
              <tr key={i}>
                <td>
                  {show(r.name)}
                  <small className="muted">
                    {" "}
                    · {show(r.kind)} · {show(r.module)}
                  </small>
                </td>
                <td>{show(r.constraint)}</td>
                <td>{show(r.observed)}</td>
                <td>{statusLabel(r.status)}</td>
              </tr>
            ))}
          </tbody>
        </table>
        {!packages.length && (
          <p className="deps-empty">
            No direct package requirements in this overview.
          </p>
        )}
      </div>
      <h3>3. Setup instructions</h3>
      <p className="muted">
        Commands are guidance only. Review the project's README, environment
        configuration, scripts and database requirements. Do not run untrusted
        code.
      </p>
      {data.steps.map((r, i) => (
        <div key={i} className="compat-check">
          <strong>
            {show(r.manager)} · {show(r.module)}
          </strong>
          <p>{show(r.action)}</p>
          {typeof r.preview === "string" && (
            <p>
              <code>{r.preview}</code>
            </p>
          )}
          <p className="muted">
            {show(r.lock_policy)}. {show(r.risk)}
          </p>
          {r.manager === "npm" && (
            <small>
              npm installs packages; npm run build only runs the project's build
              script if it exists. Review scripts before running build or start.
            </small>
          )}
        </div>
      ))}
      {!data.steps.length && (
        <p className="muted">
          No supported installation command available. Review the issues and
          project README.
        </p>
      )}
      {summary.instructions.length > 0 && (
        <>
          <h3>4. Build and run — after setup</h3>
          {summary.instructions.map((r, i) => (
            <div key={i} className="compat-check">
              <strong>
                {r.action} · {show(r.module)}
              </strong>
              <p>
                <code>{r.command}</code>
              </p>
              <p className="muted">{r.caution}</p>
            </div>
          ))}
        </>
      )}
      {data.issues.length > 0 && (
        <>
          <h3>What needs attention</h3>
          {data.issues.map((r, i) => (
            <div key={i} className="compat-check">
              <strong>
                {r.severity === "blocker" ? "Blocking issue" : "Review needed"}{" "}
                · {show(r.module)}
              </strong>
              <p>{show(r.message)}</p>
            </div>
          ))}
        </>
      )}
    </section>
  );
}
