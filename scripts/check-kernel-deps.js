// Fails if econlab-kernel depends on another package of this workspace (any kind, any target).
import { execFileSync } from "node:child_process";

const meta = JSON.parse(
  execFileSync("cargo", ["metadata", "--no-deps", "--format-version", "1", "--locked"], {
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
  }),
);
const kernel = meta.packages.find((p) => p.name === "econlab-kernel");
if (!kernel) {
  console.error("econlab-kernel not found in the workspace");
  process.exit(1);
}
const members = new Set(meta.packages.map((p) => p.name));
const bad = kernel.dependencies.filter((d) => members.has(d.name));
if (bad.length > 0) {
  console.error(`econlab-kernel must not depend on: ${bad.map((d) => `${d.name} (${d.kind ?? "normal"})`).join(", ")}`);
  process.exit(1);
}
