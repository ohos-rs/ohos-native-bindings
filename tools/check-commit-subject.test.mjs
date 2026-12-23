import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const check = fileURLToPath(new URL("./check-commit-subject.mjs", import.meta.url));

test("accept area titles with an optional breaking marker", () => {
  for (const title of [
    "release: Publish updated crates",
    "xcomponent!: Change the touch event type",
    "native_window!: Require a borrowed buffer (#123)",
  ]) {
    const result = spawnSync(process.execPath, [check], { env: { PR_TITLE: title } });
    assert.equal(result.status, 0, title);
  }
});

test("reject conventional prefixes, ambiguous areas and malformed titles", () => {
  for (const title of [
    "fix: Update the surface",
    "feat(arkui)!: Change the event",
    "arkui,ime: Move the input handler",
    "native window!: Change the event",
    "arkui: fix the layout",
    "arkui: Change the layout.",
  ]) {
    const result = spawnSync(process.execPath, [check], { env: { PR_TITLE: title } });
    assert.equal(result.status, 1, title);
    assert.match(result.stderr.toString(), /lowercase area/);
  }
});
