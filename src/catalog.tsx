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
  requirements?: Record<string, string>;
  assets: Asset[];
};
type View = {
  provider: string;
  status: string;
  error: string | null;
  snapshot: { source: string; fetched_at: number; releases: Release[] } | null;
  retry_at: number | null;
};
type Observation = {
  entry: string;
  source: string;
  scope: string;
  confidence: string;
  version: string | null;
  fetched_at: number | null;
  status: string;
  error: string | null;
};
type DailyStatus = {
  enabled: boolean;
  sources: number;
  attempted_today: number;
  last_attempt: number | null;
};
type ObservationSet = { observations: Observation[]; daily: DailyStatus };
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
    [offline, setOffline] = useState(false),
    [assetSizes, setAssetSizes] = useState<Record<string, number | null>>({}),
    [checkingSize, setCheckingSize] = useState<string | null>(null);
  const [observationBusy, setObservationBusy] = useState(false);
  async function refreshObservation(entry: string) {
    setObservationBusy(true);
    setDailyError("");
    try {
      setObservations(
        await invoke<ObservationSet>("catalog_refresh_observation", { entry }),
      );
    } catch {
      setDailyError("Source check unavailable.");
    } finally {
      setObservationBusy(false);
    }
  }
  const [observations, setObservations] = useState<ObservationSet | null>(null);
  const [dailyError, setDailyError] = useState("");
  const [dailyBusy, setDailyBusy] = useState(false);
  useEffect(() => {
    let active = true;
    const read = () =>
      invoke<ObservationSet>("catalog_observations")
        .then((v) => {
          if (active) setObservations(v);
        })
        .catch(() => {
          if (active) setDailyError("Metadata cache unavailable.");
        });
    void read();
    const timer = setInterval(() => void read(), 15000);
    return () => {
      active = false;
      clearInterval(timer);
    };
  }, []);
  async function setDaily(enabled: boolean) {
    setDailyBusy(true);
    setDailyError("");
    try {
      await invoke<DailyStatus>("catalog_set_daily", { enabled });
      setObservations(await invoke<ObservationSet>("catalog_observations"));
    } catch {
      setDailyError("Could not change daily refresh setting.");
    } finally {
      setDailyBusy(false);
    }
  }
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
  const observation = observations?.observations.find(
    (o) => o.entry === entry?.id,
  );
  const provider = entry?.provider;
  const view = provider ? views[provider] : undefined;
  const metadataOnly = provider?.startsWith("meta_") ?? false;
  async function checkSize(p: string, url: string) {
    setCheckingSize(url);
    try {
      const bytes = await invoke<number | null>("catalog_asset_size", {
        provider: p,
        url,
      });
      setAssetSizes((x) => ({ ...x, [url]: bytes }));
    } catch {
      setAssetSizes((x) => ({ ...x, [url]: null }));
    } finally {
      setCheckingSize(null);
    }
  }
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
  }, [provider, offline]);
  useEffect(() => {
    setPage(0);
    setDetails(null);
    setOs("all");
    setArch("all");
  }, [provider]);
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
      (metadataOnly ||
        (os === "all" && arch === "all") ||
        r.assets.some(matches)),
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
          <span className="tag">
            {catalog?.entries.length ?? 0} technologies
          </span>
        </div>
        <p className="muted">
          Find official releases, requirements and download references.
          Automatic installation is not available yet.
        </p>
        {observations && (
          <div className="catalog-status">
            <label>
              <input
                type="checkbox"
                checked={observations.daily.enabled}
                disabled={dailyBusy}
                onChange={(e) => void setDaily(e.target.checked)}
              />{" "}
              Daily automatic metadata refresh
            </label>
            <small>
              {observations.daily.attempted_today}/{observations.daily.sources}{" "}
              source checks scheduled or attempted in the last 24 hours. Opt in
              to network refresh while DevUnison is open. Missed checks resume
              on next launch. Disable for offline use. No installations.
            </small>
            {observations.daily.last_attempt && (
              <small>
                Last attempt: {date(observations.daily.last_attempt)}
              </small>
            )}
          </div>
        )}
        {dailyError && <p role="alert">{dailyError}</p>}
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
        {catalog && (
          <p className="muted">
            {catalog.entries.filter((e) => e.provider).length} technologies with
            configured version sources. Live availability depends on the source
            and connection.
          </p>
        )}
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
                {e.provider
                  ? "Version lookup"
                  : observations?.observations.some(
                        (o) =>
                          o.entry === e.id && o.confidence !== "reference_only",
                      )
                    ? "Source observation"
                    : "Reference only"}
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
                ? metadataOnly
                  ? "Look up published package or project releases. These are not standalone verified installers."
                  : "Look up official releases and download references."
                : observation && observation.confidence !== "reference_only"
                  ? "View independently sourced or related version metadata below."
                  : "Reference information only; no independent version feed."}
            </p>
            {entry.docs && <p className="catalog-url">{entry.docs}</p>}

            {observation && (
              <div className="catalog-status">
                <strong>
                  {observation.confidence === "third_party_metadata"
                    ? "Third-party observation (not vendor-verified)"
                    : observation.confidence === "related_release"
                      ? "Related technology release"
                      : observation.confidence === "official_metadata"
                        ? "Official version metadata"
                        : "Reference information"}
                </strong>
                <p>{observation.scope}</p>
                {observation.version && (
                  <div>
                    <small>Reported version</small>{" "}
                    <strong>{observation.version}</strong>
                  </div>
                )}
                <small>
                  Status: {label(observation.status)}
                  {observation.fetched_at
                    ? " · Checked " + date(observation.fetched_at)
                    : ""}
                </small>
                <p className="catalog-url">Source: {observation.source}</p>
                {observation.error && <p>{observation.error}</p>}
                {observation.confidence !== "reference_only" && (
                  <>
                    <small>
                      Informational only; this record never authorizes downloads
                      or installation. A failed refresh preserves the last
                      successful observation.
                    </small>
                    <button
                      className="secondary"
                      disabled={observationBusy || offline}
                      onClick={() => void refreshObservation(observation.entry)}
                    >
                      {observationBusy
                        ? "Checking…"
                        : "Check source (daily limit)"}
                    </button>
                  </>
                )}
              </div>
            )}

            {view?.snapshot?.source.includes("/tags?") && (
              <p className="muted">
                Repository tag window only. Tags do not establish release
                support or a downloadable installer.
              </p>
            )}
            {provider === "meta_nextjs" && (
              <p className="muted">
                Latest published package only; full history exceeds the current
                response budget.
              </p>
            )}
            {provider === "composer" && (
              <p className="muted">
                Historical releases depend on availability of the optional
                upstream history feed.
              </p>
            )}
            {entry.requires.length > 0 && (
              <p className="muted">
                Usually requires:{" "}
                {entry.requires
                  .map(
                    (id) =>
                      catalog?.entries.find((e) => e.id === id)?.name ?? id,
                  )
                  .join(", ")}
                . Check the selected release requirements where supplied; this
                list alone does not prove compatibility.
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
                    Offline for selected official lookup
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
                            <small>Latest stable in source</small>
                            <strong>{stable?.version ?? "Unknown"}</strong>
                          </div>
                          <div>
                            <small>LTS (if designated)</small>
                            <strong>
                              {lts?.version ?? "Not designated by source"}
                            </strong>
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
                          {!metadataOnly && (
                            <>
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
                            </>
                          )}
                        </div>
                        <p className="muted">
                          {releases.length} matching published releases.{" "}
                          {metadataOnly
                            ? "Version history is bounded by the registry feed and excludes withdrawn/deprecated records where identified."
                            : "Unavailable size or lifecycle data is not a compatibility guarantee."}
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
                                        {r.date ?? "Date not supplied"}
                                      </small>
                                    </span>
                                    <span>
                                      {metadataOnly
                                        ? "View requirements"
                                        : r.assets.filter(matches).length +
                                          " download references"}
                                    </span>
                                  </button>
                                  {details === key && (
                                    <div className="release-detail">
                                      <p>
                                        Support end date:{" "}
                                        {r.eol ?? "Not published in this feed"}
                                      </p>
                                      {r.requirements &&
                                      Object.keys(r.requirements).length > 0 ? (
                                        <div>
                                          <strong>
                                            Published requirements
                                          </strong>
                                          {Object.entries(r.requirements).map(
                                            ([k, v]) => (
                                              <p key={k}>
                                                {k}: <code>{v}</code>
                                              </p>
                                            ),
                                          )}
                                        </div>
                                      ) : (
                                        <p className="muted">
                                          Exact version requirements were not
                                          supplied. Check official
                                          documentation.
                                        </p>
                                      )}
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
                                              ? "Download size not published"
                                              : (a.size / 1048576).toFixed(1) +
                                                " MiB"}{" "}
                                            ·{" "}
                                            {a.checksum
                                              ? "Official source provides a digest (not verified yet)"
                                              : a.checksum_url
                                                ? "Checksum manifest available"
                                                : "Checksum not provided"}
                                          </small>
                                          {a.size === null && provider && (
                                            <div>
                                              {typeof assetSizes[a.url] ===
                                              "number" ? (
                                                <small>
                                                  Official server size:{" "}
                                                  {(
                                                    assetSizes[a.url]! / 1048576
                                                  ).toFixed(1)}{" "}
                                                  MiB
                                                </small>
                                              ) : (
                                                <>
                                                  <button
                                                    className="secondary"
                                                    disabled={
                                                      offline ||
                                                      checkingSize !== null
                                                    }
                                                    onClick={() =>
                                                      void checkSize(
                                                        provider,
                                                        a.url,
                                                      )
                                                    }
                                                  >
                                                    {checkingSize === a.url
                                                      ? "Checking size…"
                                                      : "Check download size"}
                                                  </button>
                                                  {assetSizes[a.url] ===
                                                    null && (
                                                    <small>
                                                      {" "}
                                                      Server did not provide a
                                                      usable size.
                                                    </small>
                                                  )}
                                                </>
                                              )}
                                            </div>
                                          )}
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
                                          {metadataOnly
                                            ? "Use the official package manager or project documentation. No platform installer is claimed for this entry."
                                            : "No verified download reference in this feed."}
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
