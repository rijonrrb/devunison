export type EvidenceRow = Record<string, unknown>;
const text = (x: unknown) => (typeof x === "string" ? x : "");
export function statusLabel(status: unknown): string {
  switch (status) {
    case "probe_match":
      return "Verified candidate";
    case "metadata_match":
      return "Matching version found (unverified)";
    case "installed_metadata_match":
      return "Installed metadata matches";
    case "detected":
      return "Found — verify version";
    case "not_found":
    case "not_observed":
      return "Not found in scan";
    case "metadata_mismatch":
    case "installed_metadata_mismatch":
    case "probe_mismatch":
      return "Version needs review";
    case "probe_not_loaded":
      return "Not loaded in tested PHP";
    case "architecture_review":
      return "Architecture needs review";
    case "conditional_review":
      return "Depends on environment";
    default:
      return "Needs verification";
  }
}
export function packageOverview(
  requirements: EvidenceRow[],
  installed: EvidenceRow[],
): EvidenceRow[] {
  const seen = new Set<string>();
  return requirements
    .filter((r) =>
      ["direct", "dev", "optional", "peer", "build", "indirect"].includes(
        text(r.kind),
      ),
    )
    .flatMap((r) => {
      const key = JSON.stringify([
        r.module,
        r.ecosystem,
        r.name,
        r.constraint,
        r.kind,
        r.conditional,
      ]);
      if (seen.has(key)) return [];
      seen.add(key);
      const matches = installed.filter(
        (i) =>
          i.module === r.module &&
          i.ecosystem === r.ecosystem &&
          i.name === r.name &&
          i.constraint === r.constraint,
      );
      const one = matches.length === 1 ? matches[0] : undefined;
      return [
        {
          ...r,
          observed: one?.version ?? null,
          status:
            r.conditional || r.kind === "optional" || r.kind === "peer"
              ? "conditional_review"
              : (one?.status ?? "unverified"),
          evidence: one?.evidence ?? "No matching installed metadata verified",
        },
      ];
    });
}
export function nextAction(
  checks: EvidenceRow[],
  issues: EvidenceRow[],
  steps: EvidenceRow[],
  partial: boolean,
) {
  if (issues.some((i) => i.severity === "blocker"))
    return "Resolve the blocking project issues before installing packages.";
  if (
    checks.some((c) =>
      [
        "not_found",
        "metadata_mismatch",
        "probe_mismatch",
        "probe_not_loaded",
        "architecture_review",
      ].includes(text(c.status)),
    )
  )
    return "Review the required software below first. Install or select compatible tools before installing project packages.";
  if (
    partial ||
    checks.some(
      (c) => !["probe_match", "metadata_match"].includes(text(c.status)),
    )
  )
    return "Verify the required software and review the setup instructions before installing packages.";
  if (steps.length)
    return "Review the package manager instructions below; run them only in a trusted project.";
  return "No supported setup recipe was identified. Consult the project's README.";
}
