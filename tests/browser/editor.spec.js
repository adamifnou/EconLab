import { execFileSync } from "node:child_process";
import { test, expect } from "@playwright/test";

// The built page, served by `vite preview` (see playwright.config.js).
function kernelVersion() {
  const meta = JSON.parse(
    execFileSync("cargo", ["metadata", "--no-deps", "--format-version", "1", "--locked"], {
      encoding: "utf8",
    }),
  );
  return meta.packages.find((p) => p.name === "econlab-kernel").version;
}

test("the page loads the engine, shows its version and starts on a new model that is ready to run", async ({
  page,
}) => {
  await page.goto("http://localhost:4173/");

  await expect(page.getByText(`Engine version ${kernelVersion()}`)).toBeVisible();
  await expect(page.getByLabel("Name")).toHaveValue("untitled");
  await expect(page.getByLabel("Seed")).toHaveValue("1");
  await expect(page.getByRole("region", { name: "Check result" })).toContainText("ready to run");
});
