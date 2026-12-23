// Run after release-plz update, with the original cargo metadata on stdin.
// Only the final, reviewed versions should reach the release PR.
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join, relative, sep } from "node:path";
import { fileURLToPath } from "node:url";

const target = "aarch64-unknown-linux-ohos";
// Keep this in sync with the rustdoc JSON format checked in publicCrates.
const toolchain = "nightly-2026-09-22";

export function packages(metadata) {
  return new Map(
    metadata.packages
      .filter(
        (pkg) =>
          pkg.publish?.length !== 0 &&
          ["crates", "sys"].includes(
            relative(metadata.workspace_root, pkg.manifest_path).split(sep)[0],
          ),
      )
      .map((pkg) => [pkg.name, pkg]),
  );
}

// Cargo's leftmost nonzero component defines compatibility. Even 0.0.x
// patches are incompatible, which matters for several of our sys crates.
function compatibility(version) {
  if (!/^\d+\.\d+\.\d+$/.test(version)) throw new Error(`Unsupported release version: ${version}`);
  const [major, minor] = version.split(".");
  if (major !== "0") return major;
  return minor === "0" ? version : `0.${minor}`;
}

function breaking(old, next) {
  return compatibility(old) !== compatibility(next);
}

function breakingVersion(version) {
  const [major, minor] = version.split(".").map(Number);
  return major ? `${major + 1}.0.0` : `0.${minor + 1}.0`;
}

// rustdoc lists every dependency in external_crates, including private ones.
// Only follow IDs in the public items themselves (signatures, fields, bounds,
// impls and re-exports). Doc links and private function bodies don't count.
export function publicCrates(doc) {
  if (doc.format_version !== 61 || doc.includes_private) {
    throw new Error(`Expected public rustdoc JSON format 61, got ${doc.format_version}`);
  }
  const names = new Set();
  function visit(value) {
    if (!value || typeof value !== "object") return;
    if (value.id != null) {
      const id = doc.paths[value.id]?.crate_id;
      if (id) names.add(doc.external_crates[id].name);
    }
    for (const child of Object.values(value)) visit(child);
  }
  for (const item of Object.values(doc.index)) {
    if (item.crate_id === 0) visit(item.inner);
  }
  return names;
}

export function localDependencies(pkg, workspace) {
  return pkg.dependencies.filter(
    (dep) =>
      dep.kind === null &&
      dep.path &&
      workspace.has(dep.name) &&
      dirname(workspace.get(dep.name).manifest_path) === dep.path,
  );
}

function publicDependencies(updates, targetDir) {
  const candidates = [...updates.values()].filter((pkg) => localDependencies(pkg, updates).length);
  const edges = new Map(candidates.map((pkg) => [pkg.name, new Set()]));
  if (!candidates.length) return edges;
  // Skip the toolchain download entirely on ordinary patch releases.
  if (process.argv.includes("--install-nightly")) {
    execFileSync(
      "rustup",
      [
        "toolchain",
        "install",
        toolchain,
        "--profile",
        "minimal",
        "--target",
        target,
        "--no-self-update",
      ],
      { stdio: ["ignore", 2, 2] },
    );
  }
  const args = candidates.flatMap((pkg) => ["-p", pkg.name]);
  for (const features of [[], ["--all-features"]]) {
    execFileSync(
      "cargo",
      [
        `+${toolchain}`,
        "doc",
        "--lib",
        "--no-deps",
        "--target",
        target,
        "--quiet",
        ...features,
        ...args,
      ],
      {
        stdio: ["ignore", 2, 2],
        env: { ...process.env, RUSTDOCFLAGS: "-Zunstable-options --output-format json" },
      },
    );
    for (const pkg of candidates) {
      const path = join(targetDir, target, "doc", pkg.name.replaceAll("-", "_") + ".json");
      const exposed = publicCrates(JSON.parse(readFileSync(path, "utf8")));
      for (const dep of localDependencies(pkg, updates)) {
        if (exposed.has(dep.name.replaceAll("-", "_"))) edges.get(pkg.name).add(dep.name);
      }
    }
  }
  return edges;
}

// release-plz has already scheduled dependency updates. Raise their version
// floor once, relative to the original release, even in a diamond or a cycle.
export function propagate(before, planned, edges) {
  const versions = new Map(planned);
  const queue = new Set();
  for (const [name, version] of planned) {
    if (breaking(before.get(name), version)) queue.add(name);
  }
  for (const dependency of queue) {
    for (const [name, deps] of edges) {
      if (!deps.has(dependency) || queue.has(name)) continue;
      versions.set(name, breakingVersion(before.get(name)));
      queue.add(name);
    }
  }
  return versions;
}

export function releaseNotes(contents, version, causes) {
  const header = contents.match(/^## \[\d+\.\d+\.\d+\].*$/m)?.[0];
  if (!header?.startsWith(`## [${version}]`)) {
    throw new Error(`Missing release-plz changelog entry for ${version}`);
  }
  const note = `### Breaking\n\n- The public API now uses ${causes.join(", ")}. Update direct dependencies to match.`;
  return contents.replace(header, `${header}\n\n${note}`);
}

function applyVersions(updates, before, versions, edges) {
  const raised = [...updates.values()].filter((pkg) => versions.get(pkg.name) !== pkg.version);
  if (!raised.length) return;
  const args = raised.map((pkg) => `${pkg.name}@${versions.get(pkg.name)}`);
  execFileSync("release-plz", ["set-version", ...args], { stdio: ["ignore", 2, 2] });
  for (const { name, manifest_path } of raised) {
    const file = join(dirname(manifest_path), "CHANGELOG.md");
    const causes = [...edges.get(name)]
      .filter((dep) => breaking(before.get(dep), versions.get(dep)))
      .map((dep) => `\`${dep}@${versions.get(dep)}\``);
    writeFileSync(file, releaseNotes(readFileSync(file, "utf8"), versions.get(name), causes));
  }
}

// New packages may have a changelog but no version delta. Keep them in the PR.
function printSummary(workspace, before, versions) {
  const files = execFileSync(
    "git",
    [
      "ls-files",
      "--modified",
      "--others",
      "--exclude-standard",
      "--",
      "crates/*/CHANGELOG.md",
      "sys/*/CHANGELOG.md",
    ],
    { encoding: "utf8" },
  ).split("\n");
  const summary = ["## Release", ""];
  const notes = [];
  for (const [name, pkg] of workspace) {
    const path = relative(process.cwd(), join(dirname(pkg.manifest_path), "CHANGELOG.md"));
    if (!files.includes(path)) continue;
    const version = versions.get(name) ?? pkg.version;
    const from = before.get(name) === version ? "" : `${before.get(name)} → `;
    summary.push(`- \`${name}\` ${from}${version}`);
    const entry = readFileSync(path, "utf8").split(/^## (?=\[\d+\.)/m)[1];
    if (entry) notes.push(`### \`${name}\` ${entry.trim()}`);
  }
  const details = `<details><summary>Changelogs</summary>\n\n${notes.join("\n\n")}\n\n</details>`;
  const body = summary.join("\n");
  console.log(body + "\n");
  console.log(
    body.length + details.length < 65000
      ? details
      : "See the updated changelogs for release notes.",
  );
}

function prepare(before) {
  const metadata = JSON.parse(
    execFileSync("cargo", ["metadata", "--format-version", "1", "--no-deps"], {
      maxBuffer: 32 * 1024 * 1024,
    }),
  );
  const workspace = packages(metadata);
  const updates = new Map([...workspace].filter(([name, pkg]) => pkg.version !== before.get(name)));
  const planned = new Map([...updates].map(([name, pkg]) => [name, pkg.version]));
  const hasBreaking = [...planned].some(([name, version]) => breaking(before.get(name), version));
  const edges = hasBreaking ? publicDependencies(updates, metadata.target_directory) : new Map();
  const versions = propagate(before, planned, edges);
  applyVersions(updates, before, versions, edges);
  printSummary(workspace, before, versions);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const original = packages(JSON.parse(readFileSync(0, "utf8")));
  prepare(new Map([...original].map(([name, pkg]) => [name, pkg.version])));
}
