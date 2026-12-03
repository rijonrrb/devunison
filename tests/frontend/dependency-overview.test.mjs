import { test } from "node:test";
import assert from "node:assert/strict";
import {
  packageOverview,
  statusLabel,
  nextAction,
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
