import { execFileSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test, expect } from "@playwright/test";

const origin = "http://localhost";
const pkgDir = new URL("../../crates/wasm/pkg/", import.meta.url);
const types = { "econlab_wasm.js": "text/javascript", "econlab_wasm_bg.wasm": "application/wasm" };

function kernelVersion() {
  const meta = JSON.parse(
    execFileSync("cargo", ["metadata", "--no-deps", "--format-version", "1", "--locked"], {
      encoding: "utf8",
    }),
  );
  return meta.packages.find((p) => p.name === "econlab-kernel").version;
}

test("Chromium engine_version() returns the kernel's Cargo version", async ({ page }) => {
  await page.route(`${origin}/**`, async (route) => {
    const { pathname } = new URL(route.request().url());
    if (pathname === "/") {
      return route.fulfill({ contentType: "text/html", body: "<!doctype html><html></html>" });
    }
    const name = pathname.replace(/^\/pkg\//, "");
    if (pathname.startsWith("/pkg/") && types[name]) {
      return route.fulfill({
        contentType: types[name],
        body: await readFile(new URL(name, pkgDir)),
      });
    }
    return route.fulfill({ status: 404, body: "not found" });
  });
  await page.goto(`${origin}/`);

  const version = await page.evaluate(async () => {
    const mod = await import("/pkg/econlab_wasm.js");
    await mod.default();
    return mod.engine_version();
  });

  expect(version).toBe(kernelVersion());
});
