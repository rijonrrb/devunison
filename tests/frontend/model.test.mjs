import { test } from "node:test";
import assert from "node:assert/strict";
import {
  pages,
  searchPages,
  formatMemory,
  readableError,
} from "../../src/ui-model.ts";
test("navigation entries have unique names and valid phases", () => {
  assert.equal(pages.length, 15);
  assert.equal(new Set(pages.map((p) => p.name)).size, pages.length);
  assert.ok(pages.every((p) => p.phase >= 2 && p.phase <= 12));
});
test("search is case-insensitive and trims whitespace", () => {
  assert.deepEqual(
    searchPages("  DATA  ").map((p) => p.name),
    ["Databases"],
  );
  assert.deepEqual(searchPages(""), []);
  assert.deepEqual(searchPages("unknown"), []);
});
test("memory displays GiB and unknown state", () => {
  assert.equal(formatMemory(32 * 1073741824), "32.0 GiB");
  assert.equal(formatMemory(null), "Unknown");
  assert.equal(formatMemory(-1), "Unknown");
});
test("error handling avoids raw unstructured exceptions", () => {
  assert.equal(
    readableError({ message: "Local database unavailable" }),
    "Local database unavailable",
  );
  assert.match(readableError("untrusted raw string"), /could not complete/);
});
test("future modules retain planned phase assignment", () => {
  assert.equal(pages.find((p) => p.name === "Downloads").phase, 6);
  assert.equal(pages.find((p) => p.name === "Databases").phase, 10);
  assert.equal(pages.find((p) => p.name === "Settings").phase, 2);
});
