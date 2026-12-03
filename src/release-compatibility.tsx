import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
type Release = { version: string; channel: string; assets: unknown[] };
type CatalogView = {
  status: string;
  snapshot: { fetched_at: number; releases: Release[] } | null;
};
type AssetResult = {
  cache_status: string;
  fetched_at: number | null;
  release_found: boolean;
  assets: {
    os: string;
    arch: string;
    size: number | null;
    platform: string;
    download_space: string;
  }[];
};
const providers = [
  ["node", "Node.js"],
  ["go", "Go"],
  ["flutter", "Flutter"],
  ["composer", "Composer"],
  ["dotnet", ".NET SDK"],
  ["jdk", "Temurin JDK"],
  ["python", "Python"],
  ["php", "PHP"],
  ["rust", "Rust"],
];
const key = (r: Release) => JSON.stringify([r.version, r.channel]);
const status = (s: string) =>
  s === "compatible" ? "Match" : s === "incompatible" ? "Mismatch" : "Unknown";
export default function ReleaseCompatibility({ volume }: { volume: string }) {
  const [provider, setProvider] = useState("node"),
    [reload, setReload] = useState(0),
    [cache, setCache] = useState<CatalogView | null>(null),
    [selected, setSelected] = useState(""),
    [error, setError] = useState(""),
    [busy, setBusy] = useState(false),
    [result, setResult] = useState<AssetResult | null>(null),
    [checking, setChecking] = useState(false);
  useEffect(() => {
    let active = true;
    setCache(null);
    setSelected("");
    setResult(null);
    setError("");
    setBusy(true);
    invoke<CatalogView>("catalog_versions", {
      provider,
      refresh: false,
      offline: true,
    })
      .then((v) => {
        if (active) {
          setCache(v);
          setSelected(
            v.snapshot?.releases[0] ? key(v.snapshot.releases[0]) : "",
          );
        }
      })
      .catch(() => {
        if (active) setError("Catalog cache unavailable.");
      })
      .finally(() => {
        if (active) setBusy(false);
      });
    return () => {
      active = false;
    };
  }, [provider, reload]);
  useEffect(() => {
    let active = true;
    setResult(null);
    setChecking(false);
    if (!cache || !selected) return;
    const r = cache.snapshot?.releases.find((r) => key(r) === selected);
    if (!r) return;
    setChecking(true);
    invoke<AssetResult>("release_asset_check", {
      provider,
      version: r.version,
      channel: r.channel,
      volume: volume || null,
    })
      .then((v) => {
        if (active) setResult(v);
      })
      .catch(() => {
        if (active)
          setError(
            "Release assessment unavailable. Rescan or reload the cache.",
          );
      })
      .finally(() => {
        if (active) setChecking(false);
      });
    return () => {
      active = false;
    };
  }, [provider, cache, selected, volume]);
  return (
    <section className="panel compat-release">
      <div className="section-title">
        <h2>Specific release asset check</h2>
        <button
          className="secondary"
          disabled={busy}
          onClick={() => setReload((n) => n + 1)}
        >
          Reload cached versions
        </button>
      </div>
      <p className="muted">
        Uses previously downloaded official metadata from the Technology
        catalog. Exact native OS and architecture matching only; no emulation
        assumed. The disk check covers the individual download size, not
        extraction, dependencies, or installation.
      </p>
      <div className="compat-controls">
        <label>
          Release provider
          <select
            aria-label="Release provider"
            value={provider}
            onChange={(e) => setProvider(e.target.value)}
          >
            {providers.map(([id, name]) => (
              <option key={id} value={id}>
                {name}
              </option>
            ))}
          </select>
        </label>
        {cache?.snapshot && (
          <label>
            Cached version
            <select
              aria-label="Cached version"
              value={selected}
              onChange={(e) => setSelected(e.target.value)}
            >
              {cache.snapshot.releases.map((r) => (
                <option key={key(r)} value={key(r)}>
                  {r.version} — {r.channel}
                </option>
              ))}
            </select>
          </label>
        )}
      </div>
      {busy && (
        <p role="status" className="muted">
          Reading local version cache…
        </p>
      )}
      {error && <p role="alert">{error}</p>}
      {cache && !cache.snapshot && (
        <p className="muted">
          No cached versions. Open Technology catalog, select the runtime,
          refresh its versions, then reload here.
        </p>
      )}
      {cache?.snapshot && (
        <p className="muted">
          Cache: {cache.status} ·{" "}
          {new Date(cache.snapshot.fetched_at * 1000).toLocaleString()} ·
          Selected volume: {volume || "None"}
        </p>
      )}
      {checking && <p role="status">Assessing individual assets…</p>}
      {result && (
        <div data-compat="release-result">
          <p className="muted">
            Current cache: {result.cache_status}.{" "}
            {result.release_found
              ? "Release found."
              : "Release is no longer in the cache; reload versions."}
          </p>
          {result.release_found && !result.assets.length && (
            <p>
              No official asset references for this release in the cached
              metadata. Compatibility is unknown.
            </p>
          )}
          {result.assets.map((a, i) => (
            <div className="compat-check" key={i}>
              <div className="section-title">
                <strong>
                  {a.os} / {a.arch}
                </strong>
                <span className={"compat-status " + a.platform}>
                  {status(a.platform)}
                </span>
              </div>
              <small>
                Download:{" "}
                {a.size === null
                  ? "Unknown"
                  : (a.size / 1048576).toFixed(2) + " MiB"}{" "}
                · Download space: {status(a.download_space)}
              </small>
            </div>
          ))}
        </div>
      )}
    </section>
  );
}
