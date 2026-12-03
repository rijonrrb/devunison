import ReleaseCompatibility from "./release-compatibility";
import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
type Cpu = {
  name: string | null;
  architecture: string | null;
  cores: number | null;
  threads: number | null;
  virtualization: boolean | null;
  slat: boolean | null;
  sse2: boolean | null;
  sse42: boolean | null;
  avx2: boolean | null;
};
type Gpu = {
  name: string;
  dedicated_bytes: number | null;
  shared_bytes: number | null;
  driver: string | null;
  vendor: number | null;
  cuda_driver_max: string | null;
  compute_capability: string | null;
  d3d11_feature_level: string | null;
  d3d12_feature_level: string | null;
  source: string;
};
type Volume = {
  id: string;
  total_bytes: number;
  free_bytes: number;
  caller_verified: boolean;
};
type Hardware = {
  os: string;
  process_arch: string;
  os_name: string | null;
  os_build: number | null;
  workstation: boolean | null;
  cpu: Cpu;
  installed_memory: number | null;
  total_memory: number | null;
  available_memory: number | null;
  gpus: Gpu[];
  gpu_enumerated: boolean;
  volumes: Volume[];
  hypervisor: boolean | null;
  wsl_feature: boolean | null;
  vm_platform: boolean | null;
  wsl_version: string | null;
  wsl_cli_version: string | null;
  wsl_kernel_version: string | null;
  warnings: string[];
  scan_ms: number;
  scanned_at_unix: number;
};
type Profile = {
  id: string;
  name: string;
  source: string;
  reviewed: string;
  scope: string;
  disk_gib: number | null;
};
type Assessment = {
  id: string;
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
type Scan = { hardware: Hardware; profiles: Profile[] };
const gib = (n: number | null) =>
  n === null ? "Unknown" : (n / 1073741824).toFixed(2) + " GiB";
const yes = (b: boolean | null) => (b === null ? "Unknown" : b ? "Yes" : "No");
const status = (s: string) =>
  s === "compatible"
    ? "Compatible (checked scope)"
    : s === "limited"
      ? "Limited compatibility"
      : s === "incompatible"
        ? "Incompatible"
        : "Unknown / unverified";
const v = (x: string | number | null) => x ?? "Unknown";
export default function Compatibility() {
  const [data, setData] = useState<Scan | null>(null),
    [busy, setBusy] = useState(false),
    [error, setError] = useState(""),
    [profile, setProfile] = useState("android-studio"),
    [volume, setVolume] = useState(""),
    [extra, setExtra] = useState("0"),
    [assessment, setAssessment] = useState<Assessment | null>(null),
    [checking, setChecking] = useState(false),
    [checkError, setCheckError] = useState("");
  const h = data?.hardware,
    p = data?.profiles.find((x) => x.id === profile);
  async function load(refresh: boolean) {
    setBusy(true);
    setError("");
    try {
      const x = await invoke<Scan>("hardware_scan", { refresh });
      setData(x);
      setVolume((old) =>
        x.hardware.volumes.some((d) => d.id === old) ? old : "",
      );
    } catch {
      setError(
        "Hardware scan could not be completed. Retry; missing facts remain unknown.",
      );
    } finally {
      setBusy(false);
    }
  }
  useEffect(() => {
    void load(false);
  }, []);
  useEffect(() => {
    let active = true;
    setAssessment(null);
    setCheckError("");
    if (!data) return;
    const n = Number(extra);
    if (!extra.trim() || !Number.isSafeInteger(n) || n < 0 || n > 1048576) {
      setChecking(false);
      setCheckError("Enter a whole number from 0 to 1,048,576 MiB.");
      return;
    }
    setChecking(true);
    invoke<Assessment>("compatibility_assess", {
      profileId: profile,
      volume: volume || null,
      extraMib: n,
    })
      .then((x) => {
        if (active) setAssessment(x);
      })
      .catch(() => {
        if (active) setCheckError("Assessment unavailable. Rescan the system.");
      })
      .finally(() => {
        if (active) setChecking(false);
      });
    return () => {
      active = false;
    };
  }, [data, profile, volume, extra]);
  return (
    <section className="compat-layout" data-compat="root">
      <div className="panel">
        <div className="section-title">
          <div>
            <h2>System inventory</h2>
            <p className="muted">
              Read-only local scan. No installation or system changes.
            </p>
          </div>
          <button
            className="secondary"
            disabled={busy}
            onClick={() => void load(true)}
          >
            Rescan
          </button>
        </div>
        {busy && (
          <p role="status" className="muted">
            Checking hardware and Windows capabilities…
          </p>
        )}
        {error && (
          <p role="alert" className="muted">
            {error}
          </p>
        )}
        {h && (
          <>
            <div data-compat="facts" className="compat-facts">
              <div>
                <small>Operating system</small>
                <strong>{v(h.os_name ?? h.os)}</strong>
                <small>
                  Build {v(h.os_build)} · Native {v(h.cpu.architecture)} ·
                  Process {h.process_arch}
                </small>
              </div>
              <div>
                <small>Processor</small>
                <strong>{v(h.cpu.name)}</strong>
                <small>
                  {v(h.cpu.cores)} cores · {v(h.cpu.threads)} threads · SSE4.2:{" "}
                  {yes(h.cpu.sse42)} · AVX2: {yes(h.cpu.avx2)}
                </small>
              </div>
              <div>
                <small>
                  {h.installed_memory === null
                    ? "OS-visible memory (installed capacity unknown)"
                    : "Physically installed memory"}
                </small>
                <strong>{gib(h.installed_memory ?? h.total_memory)}</strong>
                <small>
                  {gib(h.total_memory)} OS-visible · {gib(h.available_memory)}{" "}
                  available at scan
                </small>
              </div>
              <div>
                <small>Virtualization</small>
                <strong>
                  {h.hypervisor
                    ? "Hypervisor active"
                    : h.hypervisor === false
                      ? "No active hypervisor"
                      : "Unknown"}
                </strong>
                <small>
                  Firmware flag: {yes(h.cpu.virtualization)} · SLAT:{" "}
                  {yes(h.cpu.slat)}
                </small>
              </div>
            </div>
            <p className="muted">
              Active hypervisors can mask firmware flags. A negative flag is not
              treated as a hardware failure in that case.
            </p>
            <h2 className="compat-heading">Graphics adapters</h2>
            {!h.gpus.length && (
              <p className="muted">No GPU details available.</p>
            )}
            {h.gpus.map((g, i) => (
              <div className="compat-device" key={g.name + i}>
                <strong>{g.name}</strong>
                <small>{g.source}</small>
                <div>
                  Dedicated VRAM: {gib(g.dedicated_bytes)} · Shared:{" "}
                  {gib(g.shared_bytes)}
                </div>
                <small>
                  Driver: {v(g.driver)} · CUDA driver max:{" "}
                  {v(g.cuda_driver_max)} · Compute capability:{" "}
                  {v(g.compute_capability)} · D3D11 feature level:{" "}
                  {v(g.d3d11_feature_level)} · D3D12 feature level:{" "}
                  {v(g.d3d12_feature_level)}
                </small>
              </div>
            ))}
            <h2 className="compat-heading">Local fixed volumes</h2>
            {h.volumes.map((d) => (
              <div className="compat-device" key={d.id}>
                <div className="section-title">
                  <strong>{d.id}</strong>
                  <small>
                    {gib(d.free_bytes)}{" "}
                    {d.caller_verified
                      ? "caller-available"
                      : "reported (quota unverified)"}{" "}
                    / {gib(d.total_bytes)}
                  </small>
                </div>
                <progress
                  aria-label={d.id + " used space"}
                  max={d.total_bytes}
                  value={d.total_bytes - d.free_bytes}
                />
              </div>
            ))}
            {!h.volumes.length && (
              <p className="muted">No volume information available.</p>
            )}
            <h2 className="compat-heading">Windows development capabilities</h2>
            <dl className="facts">
              <dt>WSL optional feature</dt>
              <dd>{yes(h.wsl_feature)}</dd>
              <dt>Virtual Machine Platform</dt>
              <dd>{yes(h.vm_platform)}</dd>
              <dt>WSL Store package version</dt>
              <dd>{v(h.wsl_version)}</dd>
              <dt>WSL CLI version</dt>
              <dd>{v(h.wsl_cli_version)}</dd>
              <dt>WSL kernel version (reported)</dt>
              <dd>{v(h.wsl_kernel_version)}</dd>
              <dt>Last checked</dt>
              <dd>{new Date(h.scanned_at_unix * 1000).toLocaleString()}</dd>
              <dt>Scan duration</dt>
              <dd>{(h.scan_ms / 1000).toFixed(2)} s</dd>
            </dl>
            {h.warnings.map((w) => (
              <p className="muted" key={w}>
                {w}
              </p>
            ))}
          </>
        )}
      </div>
      <div className="panel">
        <h2>Tool compatibility</h2>
        <p className="muted">
          Checks apply to the documented profile only, not every version or
          workload. Unknown is not a pass.
        </p>
        {data && (
          <>
            <div className="compat-controls">
              <label>
                Requirement profile
                <select
                  aria-label="Requirement profile"
                  value={profile}
                  onChange={(e) => setProfile(e.target.value)}
                >
                  {data.profiles.map((x) => (
                    <option value={x.id} key={x.id}>
                      {x.name}
                    </option>
                  ))}
                </select>
              </label>
              <label>
                Installation volume
                <select
                  aria-label="Installation volume"
                  value={volume}
                  onChange={(e) => setVolume(e.target.value)}
                >
                  <option value="">Select a volume</option>
                  {h?.volumes.map((d) => (
                    <option key={d.id} value={d.id}>
                      {d.id} — {gib(d.free_bytes)} free
                    </option>
                  ))}
                </select>
              </label>
              <label>
                Additional estimated space (MiB)
                <input
                  aria-label="Additional estimated space (MiB)"
                  type="number"
                  min="0"
                  max="1048576"
                  step="1"
                  value={extra}
                  onChange={(e) => setExtra(e.target.value)}
                />
              </label>
            </div>
            <p className="muted">
              Additional estimate is added to the profile minimum. Extraction,
              caches, user quotas and system-drive requirements may need more
              space.
            </p>
            {p && (
              <div className="compat-source">
                <strong>Scope</strong>
                <p>{p.scope}</p>
                <small>Reviewed: {p.reviewed}</small>
                <p className="catalog-url">
                  {p.source || "Official source not verified"}
                </p>
              </div>
            )}
            {checking && (
              <p role="status" className="muted">
                Evaluating requirements…
              </p>
            )}
            {checkError && <p role="alert">{checkError}</p>}
            {assessment && (
              <div data-compat="assessment">
                <h2 className={"compat-status " + assessment.status}>
                  {status(assessment.status)}
                </h2>
                {assessment.checks.map((c, i) => (
                  <div className="compat-check" key={c.label + i}>
                    <div className="section-title">
                      <strong>{c.label}</strong>
                      <span className={"compat-status " + c.status}>
                        {status(c.status)}
                      </span>
                    </div>
                    <small>{c.basis}</small>
                    <p>Detected: {c.actual}</p>
                    <p>Required: {c.requirement}</p>
                  </div>
                ))}
                <p className="muted">
                  <strong>Alternative:</strong> {assessment.alternative}
                </p>
              </div>
            )}
          </>
        )}
      </div>
      {h && <ReleaseCompatibility volume={volume} />}
      <div className="panel">
        <h2>DevUnison requirements</h2>
        <p className="muted">
          Current development build: Windows x64 validated on a real host.
          WebView2 is needed at runtime. Actual minimum RAM/CPU and low-end
          performance are not yet established; no guessed minimum is advertised.
          macOS native validation is deferred.
        </p>
        <p className="muted">
          Hardware results stay in local process memory; the application does
          not upload the inventory.
        </p>
      </div>
    </section>
  );
}
