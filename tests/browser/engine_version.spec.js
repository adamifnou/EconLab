import { execFileSync } from "node:child_process";
import { test, expect } from "@playwright/test";
import { callEngine, openEngine } from "./engine_page.js";

function kernelVersion() {
  const meta = JSON.parse(
    execFileSync("cargo", ["metadata", "--no-deps", "--format-version", "1", "--locked"], {
      encoding: "utf8",
    }),
  );
  return meta.packages.find((p) => p.name === "econlab-kernel").version;
}

test("Chromium engine_version() returns the kernel's Cargo version", async ({ page }) => {
  await openEngine(page);
  const version = await callEngine(page, "engine_version");

  expect(version).toBe(kernelVersion());
});
