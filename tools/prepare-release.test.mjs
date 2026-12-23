import assert from "node:assert/strict";
import { test } from "node:test";
import {
  localDependencies,
  packages,
  propagate,
  publicCrates,
  releaseNotes,
} from "./prepare-release.mjs";

function plan(before, planned, dependencies) {
  const edges = new Map(Object.entries(dependencies).map(([name, deps]) => [name, new Set(deps)]));
  const versions = propagate(
    new Map(Object.entries(before)),
    new Map(Object.entries(planned)),
    edges,
  );
  return Object.fromEntries(versions);
}

test("release #247 promotes both XComponent consumers and leaves the UDMF patches alone", () => {
  const before = {
    xcomponent: "0.6.3",
    arkui: "0.6.7",
    camera: "0.3.4",
    udmf: "0.1.3",
    pasteboard: "0.1.3",
  };
  const planned = {
    xcomponent: "0.7.0",
    arkui: "0.6.8",
    camera: "0.3.5",
    udmf: "0.1.4",
    pasteboard: "0.1.4",
  };
  const deps = { arkui: ["xcomponent", "udmf"], camera: ["xcomponent"], pasteboard: ["udmf"] };
  const result = plan(before, planned, deps);
  assert.deepEqual(result, { ...planned, arkui: "0.7.0", camera: "0.4.0" });
  assert.deepEqual(plan(before, result, deps), result);
});

test("propagates through a diamond once and preserves a larger planned bump", () => {
  const before = { raw: "0.6.0", a: "0.4.0", b: "1.2.3", top: "0.8.5", other: "2.0.0" };
  const planned = { raw: "0.7.0", a: "0.4.1", b: "1.3.0", top: "0.8.6", other: "4.0.0" };
  const deps = { top: ["a", "b"], b: ["raw"], a: ["raw"], other: ["top"] };
  assert.deepEqual(plan(before, planned, deps), {
    ...planned,
    a: "0.5.0",
    b: "2.0.0",
    top: "0.9.0",
  });
});

test("respects Cargo compatibility boundaries and stops at private dependencies", () => {
  const before = { raw: "0.0.6", api: "0.1.1", private: "0.4.0", top: "1.2.0" };
  const planned = { raw: "0.0.7", api: "0.1.2", private: "0.4.1", top: "1.2.1" };
  const deps = { api: ["raw"], private: [], top: ["private"] };
  assert.deepEqual(plan(before, planned, deps), { ...planned, api: "0.2.0" });
  assert.deepEqual(
    plan({ raw: "1.0.0", api: "0.1.1" }, { raw: "1.1.0", api: "0.1.2" }, { api: ["raw"] }),
    { raw: "1.1.0", api: "0.1.2" },
  );
  assert.deepEqual(plan({}, {}, {}), {});
});

test("rustdoc includes nested types and re-exports, excluding doc links and external impls", () => {
  const doc = {
    format_version: 61,
    includes_private: false,
    index: {
      1: {
        crate_id: 0,
        links: { Example: 8 },
        inner: {
          function: {
            sig: {
              inputs: [["arg", { resolved_path: { id: 5, args: [{ resolved_path: { id: 6 } }] } }]],
            },
          },
        },
      },
      2: { crate_id: 0, inner: { use: { id: 7 } } },
      3: { crate_id: 2, inner: { impl: { trait: { id: 8 } } } },
    },
    paths: { 5: { crate_id: 0 }, 6: { crate_id: 1 }, 7: { crate_id: 2 }, 8: { crate_id: 3 } },
    external_crates: { 1: { name: "api" }, 2: { name: "raw" }, 3: { name: "internal" } },
  };
  assert.deepEqual(publicCrates(doc), new Set(["api", "raw"]));
  assert.throws(() => publicCrates({ ...doc, includes_private: true }));
  assert.throws(() => publicCrates({ ...doc, format_version: 99 }));
});

test("only consider publishable native packages and normal local dependencies, including optional aliases", () => {
  const pkg = (name, dir, publish = null) => ({
    name,
    manifest_path: `/repo/${dir}/${name}/Cargo.toml`,
    publish,
  });
  const workspace = packages({
    workspace_root: "/repo",
    packages: [
      pkg("raw", "sys"),
      pkg("api", "crates"),
      pkg("tool", "tools"),
      pkg("demo", "examples"),
      pkg("hidden", "crates", []),
    ],
  });
  assert.deepEqual([...workspace.keys()], ["raw", "api"]);
  const dep = { name: "raw", path: "/repo/sys/raw", kind: null, optional: true, rename: "ffi" };
  const dependencies = [
    dep,
    { ...dep, kind: "dev" },
    { ...dep, kind: "build" },
    { ...dep, path: null },
    { ...dep, path: "/other/raw" },
  ];
  assert.deepEqual(localDependencies({ dependencies }, workspace), [dep]);
});

test("only annotate the newly generated changelog entry", () => {
  const notes =
    "## [Unreleased]\n\n## [0.5.0](url) - 2026-12-13\n\n### Fixed\n\n- Fix\n\n## [0.4.0]\n";
  const updated = releaseNotes(notes, "0.5.0", ["`a@0.7.0`"]);
  assert.match(updated, /### Breaking\n\n- .*a@0\.7\.0/);
  assert.ok(updated.endsWith(notes.slice(notes.indexOf("### Fixed"))));
  assert.throws(() => releaseNotes(notes, "0.4.0", ["a"]));
});
