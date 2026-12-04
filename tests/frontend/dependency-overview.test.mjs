import { test } from "node:test";
import assert from "node:assert/strict";
import {
  packageOverview,
  statusLabel,
  nextAction,
  verificationActions,
  verificationCandidates,
} from "../../src/dependency-overview-model.ts";
test("same package status respects module, ecosystem and required version", () => {
  const req = {
    module: "app",
    ecosystem: "node",
    name: "express",
    kind: "direct",
    constraint: "^5",
    conditional: false,
  };
  const installed = {
    ...req,
    version: "5.1.0",
    status: "installed_metadata_match",
  };
  assert.equal(packageOverview([req], [installed])[0].observed, "5.1.0");
  assert.equal(
    packageOverview([req], [{ ...installed, module: "other" }])[0].status,
    "unverified",
  );
  assert.equal(
    packageOverview([{ ...req, conditional: true }], [installed])[0].status,
    "conditional_review",
  );
  assert.equal(packageOverview([req, req], [installed]).length, 1);
});
test("blockers and incomplete scans cannot imply readiness", () => {
  assert.match(
    nextAction([], [{ severity: "blocker" }], [], false),
    /blocking/,
  );
  assert.match(
    nextAction([{ status: "not_found" }], [], [], false),
    /required software/,
  );
  assert.match(nextAction([], [], [], true), /Verify/);
  assert.equal(statusLabel("not_observed"), "Not found in scan");
});

test("local verification commands match the selected ecosystem and root lock", () => {
  assert.deepEqual(
    verificationActions("node", ["package.json", "pnpm-lock.yaml"]).map(
      (x) => x.command,
    ),
    ["dependency_probe_candidate", "dependency_validate_pnpm"],
  );
  assert.ok(
    verificationActions("php", ["composer.json", "composer.lock"]).some(
      (x) => x.command === "dependency_validate_composer",
    ),
  );
  assert.ok(
    verificationActions("python", ["pyproject.toml"]).some(
      (x) => x.command === "dependency_validate_python",
    ),
  );
  assert.equal(
    verificationActions("node", ["child/package-lock.json"]).length,
    1,
  );
  assert.equal(verificationActions("npm", ["package.json"]).length, 0);
  assert.equal(
    verificationCandidates("node", [
      { tool: "node", path: "C:/node.exe", wrapper: false },
      { tool: "node", path: "C:/node.cmd", wrapper: true },
      { tool: "php", path: "C:/php.exe", wrapper: false },
    ]).length,
    1,
  );
});

test("Yarn lock selects native verification", () =>
  assert.ok(
    verificationActions("node", ["package.json", "yarn.lock"]).some(
      (x) => x.command === "dependency_validate_yarn",
    ),
  ));

test("Go manifest selects native module graph", () =>
  assert.ok(
    verificationActions("go", ["go.mod"]).some(
      (x) => x.command === "dependency_validate_go",
    ),
  ));

test("Bun text lock selects native frozen validation", () =>
  assert.ok(
    verificationActions("bun", ["package.json", "bun.lock"]).some(
      (x) => x.command === "dependency_validate_bun",
    ),
  ));
