import { readFileSync } from "node:fs";

const messageFile = process.argv[2];
const subject = messageFile
  ? readFileSync(messageFile, "utf8")
      .split(/\r?\n/)
      .find((line) => line.trim() && !line.startsWith("#"))
  : process.env.PR_TITLE;

// Git generates these local subjects. The final squash title is checked separately.
if (messageFile && /^(Merge |Revert "|fixup! |squash! |amend! )/.test(subject)) process.exit(0);

const match = /^([a-z][a-z0-9]*(?:[_-][a-z0-9]+)*)!?: ([A-Z].*)$/.exec(subject ?? "");
if (
  !match ||
  ["feat", "fix", "chore", "refactor", "perf", "style"].includes(match[1]) ||
  match[2]
    .replace(/ \(#\d+\)$/, "")
    .trimEnd()
    .endsWith(".")
) {
  console.error(
    "Use one lowercase area and a capitalized imperative sentence without a final period.\n" +
      "  arkui: Keep the selected item visible\n" +
      "  xcomponent!: Change the touch event type",
  );
  process.exitCode = 1;
}
