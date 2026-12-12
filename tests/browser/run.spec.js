import { readFile } from "node:fs/promises";
import { test, expect } from "@playwright/test";

const read = (path) => readFile(new URL(path, import.meta.url), "utf8");

// Every figure of a summary, keyed by the label the Results table shows.
function figures(summary) {
  const out = {};
  for (const [type, n] of Object.entries(summary.living)) out[`living ${type}`] = n;
  for (const [resource, n] of Object.entries(summary.stocks)) out[`stock ${resource}`] = n;
  for (const [type, props] of Object.entries(summary.properties))
    for (const [prop, { sum, mean }] of Object.entries(props)) {
      out[`${type} ${prop} (sum)`] = sum;
      out[`${type} ${prop} (mean)`] = mean;
    }
  return out;
}

test("running first-village for 30 days shows the same figures as the native run", async ({ page }) => {
  const expected = JSON.parse(await read("../fixtures/first-village-day-30.json"));

  await page.goto("http://localhost:4173/");
  await page.getByLabel("Open example", { exact: true }).selectOption("first-village.json");

  const run = page.getByRole("region", { name: "Run", exact: true });
  await run.getByLabel("Run for", { exact: true }).fill("30");
  await run.getByLabel("Unit", { exact: true }).selectOption("days");
  await run.getByRole("button", { name: "Run", exact: true }).click();

  await expect(page.getByRole("region", { name: "Run status", exact: true })).toContainText("done");

  const table = page.getByRole("region", { name: "Results", exact: true }).getByRole("table", { name: "Latest summary" });
  await expect(table.locator("caption")).toHaveText("Day 30");
  for (const [label, value] of Object.entries(figures(expected))) {
    const row = table.getByRole("row").filter({ has: page.getByRole("cell", { name: label, exact: true }) });
    await expect(row.getByRole("cell").nth(1), label).toHaveText(String(value));
  }
});
