import { useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
type Entry = {
  id: string;
  name: string;
  kind: string;
  tier: number;
  provider: string | null;
  docs: string | null;
  language: string | null;
  requires: string[];
  support: string;
};
type Catalog = { schema_version: number; revision: string; entries: Entry[] };
type Asset = {
  os: string;
  arch: string;
  url: string;
  size: number | null;
  checksum: string | null;
  checksum_url: string | null;
  signature_url: string | null;
};
type Release = {
  version: string;
  channel: string;
  date: string | null;
  eol: string | null;
  notes: string | null;
  assets: Asset[];
};
type View = {
  provider: string;
  status: string;
  error: string | null;
  snapshot: { source: string; fetched_at: number; releases: Release[] } | null;
  retry_at: number | null;
};
const label = (x: string) => x.replaceAll("_", " ");
const date = (x: number) => new Date(x * 1000).toLocaleString();
export default function TechnologyCatalog() {
  const [catalog, setCatalog] = useState<Catalog | null>(null),
    [error, setError] = useState(""),
    [q, setQ] = useState(""),
    [kind, setKind] = useState("all"),
    [lang, setLang] = useState("all"),
    [selected, setSelected] = useState<string | null>(null),
    [views, setViews] = useState<Record<string, View>>({}),
    [busy, setBusy] = useState<string[]>([]),
    [channel, setChannel] = useState("stable"),
    [os, setOs] = useState("all"),
    [arch, setArch] = useState("all"),
    [page, setPage] = useState(0),
    [details, setDetails] = useState<string | null>(null),
    [offline, setOffline] = useState(false);
  useEffect(() => {
    let active = true;
    invoke<Catalog>("catalog_list")
      .then((v) => {
        if (active) setCatalog(v);
      })
      .catch(() => {
        if (active) setError("Catalog could not be loaded.");
      });
    return () => {
      active = false;
    };
  }, []);
  const entries = useMemo(
    () =>
      catalog?.entries
        .filter(
          (e) =>
            (kind === "all" || e.kind === kind) &&
            (lang === "all" || e.language === lang || e.id === lang) &&
            (!q.trim() ||
              (e.name + " " + e.kind + " " + e.id)
                .toLowerCase()
                .includes(q.trim().toLowerCase())),
        )
        .sort((a, b) => a.tier - b.tier || a.name.localeCompare(b.name)) ?? [],
    [catalog, kind, lang, q],
  );
  const entry = catalog?.entries.find((e) => e.id === selected);
  const provider = entry?.provider;
  const view = provider ? views[provider] : undefined;
  async function load(p: string, refresh: boolean, localOnly: boolean) {
    setBusy((x) => [...x, p]);
    setError("");
    try {
      const v = await invoke<View>("catalog_versions", {
        provider: p,
        refresh,
        offline: localOnly,
      });
      setViews((x) => ({ ...x, [p]: v }));
    } catch {
      setError("Version metadata unavailable. Check local storage or retry.");
    } finally {
      setBusy((x) => x.filter((v) => v !== p));
    }
  }
  useEffect(() => {
    if (provider) void load(provider, false, offline);
    if (!provider || offline) return;
    const timer = setInterval(
      () => void load(provider, false, false),
      6 * 3600 * 1000,
    );
    return () => clearInterval(timer);
    setPage(0);
    setDetails(null);
  }, [provider, offline]);
  useEffect(() => {
    setPage(0);
    setDetails(null);
  }, [channel, os, arch]);
  const matches = (a: Asset) =>
    (os === "all" || a.os === os || a.os === "any") &&
    (arch === "all" || a.arch === arch || a.arch === "any");
  const releases = (view?.snapshot?.releases ?? []).filter(
    (r) =>
      (channel === "all" ||
        (channel === "stable"
          ? ["stable", "lts"].includes(r.channel)
          : r.channel === channel)) &&
      ((os === "all" && arch === "all") || r.assets.some(matches)),
  );
  const stable = view?.snapshot?.releases.find(
    (r) => r.channel === "stable" || r.channel === "lts",
  );
  const lts = view?.snapshot?.releases.find((r) => r.channel === "lts");
  return (
    <section className="catalog-layout">
      <div className="panel">
        <div className="section-title">
          <h2>Technology catalog</h2>
          <span className="tag">{catalog?.entries.length ?? 0} entries</span>
        </div>
        <p className="muted">
          Discovery only. Installation and managed support require later
          validation.
        </p>
        <div className="catalog-filters">
          <input
            aria-label="Search technologies"
            placeholder="Search languages, frameworks, tools…"
            value={q}
            onChange={(e) => setQ(e.target.value)}
          />
          <select
            aria-label="Technology type"
            value={kind}
            onChange={(e) => setKind(e.target.value)}
          >
            <option value="all">All types</option>
            {[...new Set(catalog?.entries.map((x) => x.kind) ?? [])]
              .sort()
              .map((x) => (
                <option key={x} value={x}>
                  {label(x)}
                </option>
              ))}
          </select>
          <select
            aria-label="Language"
            value={lang}
            onChange={(e) => setLang(e.target.value)}
          >
            <option value="all">All languages</option>
            {catalog?.entries
              .filter((x) => x.kind === "language")
              .map((x) => (
                <option key={x.id} value={x.id}>
                  {x.name}
                </option>
              ))}
          </select>
        </div>
        {error && (
          <p role="alert" className="muted">
            {error}
          </p>
        )}
        {!catalog && <p role="status">Loading catalog…</p>}
        <div className="catalog-list">
          {entries.map((e) => (
            <button
              key={e.id}
              className={
                selected === e.id ? "catalog-item chosen" : "catalog-item"
              }
              onClick={() => setSelected(e.id)}
            >
              <span>
                <strong>{e.name}</strong>
                <small>
                  {label(e.kind)} · Tier {e.tier}
                </small>
              </span>
              <span className="tag">
                {e.provider ? "Live metadata" : "Catalog only"}
              </span>
            </button>
          ))}
          {catalog && !entries.length && <p className="muted">No matches.</p>}
        </div>
        <small>
          Schema {catalog?.schema_version ?? "—"} · Revision{" "}
          {catalog?.revision ?? "—"}
        </small>
      </div>
      <div className="panel catalog-detail">
        {!entry ? (
          <>
            <h2>Select a technology</h2>
            <p className="muted">
              Explore the catalog and official version information.
            </p>
          </>
        ) : (
          <>
            <div className="section-title">
              <h2>{entry.name}</h2>
              <span className="tag">{label(entry.kind)}</span>
            </div>
            <p className="muted">
              {entry.provider
                ? "Official release discovery enabled; binaries are not installed."
                : "Catalog entry only; release discovery has not been enabled."}
            </p>
            {entry.docs && <p className="catalog-url">{entry.docs}</p>}
            {entry.requires.length > 0 && (
              <p className="muted">
                Baseline prerequisite hints:{" "}
                {entry.requires
                  .map(
                    (id) =>
                      catalog?.entries.find((e) => e.id === id)?.name ?? id,
                  )
                  .join(", ")}
                . Exact version requirements are checked in later phases.
              </p>
            )}
            {provider && (
              <>
                <div className="section-title">
                  <label>
                    <input
                      type="checkbox"
                      checked={offline}
                      onChange={(e) => setOffline(e.target.checked)}
                    />{" "}
                    Offline only
                  </label>
                  <button
                    className="secondary"
                    disabled={busy.includes(provider) || offline}
                    onClick={() => void load(provider, true, false)}
                  >
                    Refresh versions
                  </button>
                </div>
                {busy.includes(provider) && (
                  <p role="status" className="muted">
                    Checking official metadata… Cached data stays visible.
                  </p>
                )}
                {view && (
                  <>
                    <div className="catalog-status">
                      <strong>{label(view.status)}</strong>
                      {view.snapshot && (
                        <small>Fetched {date(view.snapshot.fetched_at)}</small>
                      )}
                      {view.retry_at && (
                        <small>Retry after {date(view.retry_at)}</small>
                      )}
                      {view.error && <p>{view.error}</p>}
                    </div>
                    {view.snapshot && (
                      <>
                        <p className="catalog-url">
                          Source: {view.snapshot.source}
                        </p>
                        <div className="catalog-stats">
                          <div>
                            <small>Latest stable</small>
                            <strong>{stable?.version ?? "Unknown"}</strong>
                          </div>
                          <div>
                            <small>Latest LTS</small>
                            <strong>{lts?.version ?? "Not supplied"}</strong>
                          </div>
                        </div>
                        <div className="catalog-filters">
                          <select
                            aria-label="Release channel"
                            value={channel}
                            onChange={(e) => setChannel(e.target.value)}
                          >
                            {[
                              "stable",
                              "lts",
                              "all",
                              "preview",
                              "beta",
                              "rc",
                              "alpha",
                              "dev",
                            ].map((x) => (
                              <option key={x} value={x}>
                                {label(x)}
                              </option>
                            ))}
                          </select>
                          <select
                            aria-label="Asset platform"
                            value={os}
                            onChange={(e) => setOs(e.target.value)}
                          >
                            {["all", "windows", "macos"].map((x) => (
                              <option key={x}>{x}</option>
                            ))}
                          </select>
                          <select
                            aria-label="Asset architecture"
                            value={arch}
                            onChange={(e) => setArch(e.target.value)}
                          >
                            {["all", "x64", "arm64", "x86"].map((x) => (
                              <option key={x}>{x}</option>
                            ))}
                          </select>
                        </div>
                        <p className="muted">
                          {releases.length} matching releases. Missing metadata
                          is unknown, not a compatibility guarantee.
                        </p>
                        <div className="release-list">
                          {releases
                            .slice(page * 20, page * 20 + 20)
                            .map((r, i) => {
                              const key = r.version + "-" + r.channel + "-" + i;
                              return (
                                <div className="release" key={key}>
                                  <button
                                    className="catalog-item"
                                    onClick={() =>
                                      setDetails(details === key ? null : key)
                                    }
                                  >
                                    <span>
                                      <strong>{r.version}</strong>
                                      <small>
                                        {label(r.channel)} ·{" "}
                                        {r.date ?? "Date unknown"}
                                      </small>
                                    </span>
                                    <span>
                                      {r.assets.filter(matches).length} assets
                                    </span>
                                  </button>
                                  {details === key && (
                                    <div className="release-detail">
                                      <p>End of life: {r.eol ?? "Unknown"}</p>
                                      {r.notes && (
                                        <p className="catalog-url">
                                          Release notes: {r.notes}
                                        </p>
                                      )}
                                      {r.assets.filter(matches).map((a) => (
                                        <div className="asset" key={a.url}>
                                          <strong>
                                            {a.os} / {a.arch}
                                          </strong>
                                          <p className="catalog-url">{a.url}</p>
                                          <small>
                                            {a.size === null
                                              ? "Size unknown"
                                              : (a.size / 1048576).toFixed(1) +
                                                " MiB"}{" "}
                                            ·{" "}
                                            {a.checksum
                                              ? "Upstream digest supplied"
                                              : a.checksum_url
                                                ? "Checksum manifest available"
                                                : "Checksum unknown"}
                                          </small>
                                          {a.checksum && (
                                            <p className="catalog-url">
                                              {a.checksum}
                                            </p>
                                          )}
                                          {a.checksum_url && (
                                            <p className="catalog-url">
                                              Checksum: {a.checksum_url}
                                            </p>
                                          )}
                                          {a.signature_url && (
                                            <p className="catalog-url">
                                              Signature reference:{" "}
                                              {a.signature_url}
                                            </p>
                                          )}
                                        </div>
                                      ))}
                                      {!r.assets.length && (
                                        <p>
                                          No verified asset reference in this
                                          feed.
                                        </p>
                                      )}
                                    </div>
                                  )}
                                </div>
                              );
                            })}
                        </div>
                        <div className="section-title">
                          <button
                            className="secondary"
                            disabled={page === 0}
                            onClick={() => setPage((x) => x - 1)}
                          >
                            Previous
                          </button>
                          <small>
                            Page {page + 1} /{" "}
                            {Math.max(1, Math.ceil(releases.length / 20))}
                          </small>
                          <button
                            className="secondary"
                            disabled={(page + 1) * 20 >= releases.length}
                            onClick={() => setPage((x) => x + 1)}
                          >
                            Next
                          </button>
                        </div>
                      </>
                    )}
                  </>
                )}
              </>
            )}
          </>
        )}
      </div>
    </section>
  );
}
