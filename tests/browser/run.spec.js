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

const runRegion = (page) => page.getByRole("region", { name: "Run", exact: true });
const runButton = (page) => runRegion(page).getByRole("button", { name: "Run", exact: true });

test("Run is disabled while the check refuses the model, and enabled again once it is fine", async ({ page }) => {
  await page.goto("http://localhost:4173/");
  await page.getByLabel("Open example", { exact: true }).selectOption("first-village.json");
  const check = page.getByRole("region", { name: "Check result", exact: true });
  await expect(check).toContainText("ready to run");
  await expect(runButton(page)).toBeEnabled();

  await page.getByRole("button", { name: "Remove module subsistence", exact: true }).click();
  await expect(check).toContainText(
    "module administrative_allocation requires interface household_demand version 2, which no earlier module provides",
  );
  await expect(check).not.toHaveAttribute("aria-busy", "true");
  await expect(runButton(page)).toBeDisabled();

  await page.getByLabel("Open example", { exact: true }).selectOption("first-village.json");
  await expect(check).toContainText("ready to run");
  await expect(runButton(page)).toBeEnabled();
});

test("years cannot be chosen when the calendar has no year period", async ({ page }) => {
  await page.goto("http://localhost:4173/");
  await expect(page.getByLabel("Name", { exact: true })).toHaveValue("untitled");

  const unit = runRegion(page).getByLabel("Unit", { exact: true });
  await expect(unit.locator("option", { hasText: "days" })).toBeEnabled();
  await expect(unit.locator("option", { hasText: "years" })).toBeDisabled();
});

test("a year of growth-village is charted, and the figures change while it runs", async ({ page }) => {
  test.setTimeout(240_000);
  await page.goto("http://localhost:4173/");
  await page.getByLabel("Open example", { exact: true }).selectOption("growth-village.json");
  await page
    .getByRole("group", { name: "Module issued_money", exact: true })
    .getByLabel("amount", { exact: true })
    .fill("20");
  await expect(page.getByRole("region", { name: "Check result", exact: true })).toContainText("ready to run");

  const run = runRegion(page);
  const results = page.getByRole("region", { name: "Results", exact: true });
  const table = results.getByRole("table", { name: "Latest summary" });
  const status = page.getByRole("region", { name: "Run status", exact: true });
  const labels = ["living household", "household money (sum)", "bakery price (mean)"];
  const readings = async () =>
    Object.fromEntries(
      await Promise.all(
        labels.map(async (label) => [
          label,
          await table
            .getByRole("row")
            .filter({ has: page.getByRole("cell", { name: label, exact: true }) })
            .getByRole("cell")
            .nth(1)
            .textContent(),
        ]),
      ),
    );
  const runFor = async (n, unit, lastDay) => {
    await run.getByLabel("Run for", { exact: true }).fill(n);
    await run.getByLabel("Unit", { exact: true }).selectOption(unit);
    await runButton(page).click();
    await expect(table.locator("caption")).toHaveText(`Day ${lastDay}`, { timeout: 200_000 });
    await expect(status).toContainText("done");
  };

  await runFor("1", "days", 1);
  const day1 = await readings();
  await runFor("1", "years", 360);
  const year1 = await readings();
  for (const label of labels) expect(year1[label], label).not.toBe(day1[label]);

  const chart = (name) => results.getByRole("figure", { name, exact: true });
  for (const name of ["Living", "Stocks", "Properties"]) {
    await expect(chart(name).locator("canvas").first()).toBeAttached();
  }
  await expect(chart("Living").locator(".u-legend")).toContainText("living household");
  await expect(chart("Properties").locator(".u-legend")).toContainText("household money (sum)");
  await results.getByLabel("Property statistic", { exact: true }).selectOption("mean");
  await expect(chart("Properties").locator(".u-legend")).toContainText("bakery price (mean)");
});

async function openGrowth(page, amount) {
  await page.goto("http://localhost:4173/");
  await page.getByLabel("Open example", { exact: true }).selectOption("growth-village.json");
  if (amount) {
    await page
      .getByRole("group", { name: "Module issued_money", exact: true })
      .getByLabel("amount", { exact: true })
      .fill(amount);
  }
  await expect(page.getByRole("region", { name: "Check result", exact: true })).toContainText("ready to run");
}

test("Pause holds the run, Resume carries on, Stop keeps the results", async ({ page }) => {
  test.setTimeout(120_000);
  await openGrowth(page);
  const run = runRegion(page);
  const status = page.getByRole("region", { name: "Run status", exact: true });
  const results = page.getByRole("region", { name: "Results", exact: true });
  const caption = results.getByRole("table", { name: "Latest summary" }).locator("caption");
  const button = (name) => run.getByRole("button", { name, exact: true });

  await run.getByLabel("Run for", { exact: true }).fill("50");
  await run.getByLabel("Unit", { exact: true }).selectOption("years");
  await button("Run").click();
  await expect(status).toContainText(/^day \d+ of/);

  await button("Pause").click();
  await expect(status).toHaveText("paused");
  const held = await caption.textContent();
  await page.waitForTimeout(500);
  await expect(caption).toHaveText(held);

  await button("Resume").click();
  await expect(caption).not.toHaveText(held);

  await button("Stop").click();
  await expect(status).toHaveText("stopped");
  await expect(caption).toHaveText(/^Day \d+$/);
  await expect(results.getByRole("table", { name: "Latest summary" }).getByRole("row").nth(1)).toBeVisible();
  await expect(results.getByRole("figure", { name: "Living", exact: true }).locator("canvas").first()).toBeAttached();
});

test("a step error is shown with the engine's message and the last good summary is kept", async ({ page }) => {
  await openGrowth(page, "4611686018427387904");
  const run = runRegion(page);
  await run.getByLabel("Run for", { exact: true }).fill("10");
  await run.getByLabel("Unit", { exact: true }).selectOption("days");
  await runButton(page).click();

  const status = page.getByRole("region", { name: "Run status", exact: true });
  await expect(status).toContainText("failed");
  await expect(status).toContainText("an amount is too large");
  await expect(status).toContainText("at tick 2");
  await expect(
    page.getByRole("region", { name: "Results", exact: true }).getByRole("table", { name: "Latest summary" }).locator("caption"),
  ).toHaveText("Day 1");
});

test("Run needs a whole number of at least 1 in Run for", async ({ page }) => {
  await page.goto("http://localhost:4173/");
  await page.getByLabel("Open example", { exact: true }).selectOption("first-village.json");
  await expect(page.getByRole("region", { name: "Check result", exact: true })).toContainText("ready to run");
  const input = runRegion(page).getByLabel("Run for", { exact: true });

  for (const bad of ["0", "-1", "2.5", ""]) {
    await input.fill(bad);
    await expect(runButton(page), `Run for "${bad}"`).toBeDisabled();
  }
  await input.fill("3");
  await expect(runButton(page)).toBeEnabled();
});

test("a year of wheat-village is changed, checked and run to the end", async ({ page }) => {
  test.setTimeout(240_000);
  await page.goto("http://localhost:4173/");
  await page.getByLabel("Open example", { exact: true }).selectOption("wheat-village.json");
  await page
    .getByRole("group", { name: "Module materials_recipe", exact: true })
    .getByLabel("material_per_batch", { exact: true })
    .fill("2");
  await expect(page.getByRole("region", { name: "Check result", exact: true })).toContainText("ready to run");

  const run = runRegion(page);
  await run.getByLabel("Run for", { exact: true }).fill("1");
  await run.getByLabel("Unit", { exact: true }).selectOption("years");
  await runButton(page).click();

  await expect(page.getByRole("region", { name: "Run status", exact: true })).toContainText("done", {
    timeout: 200_000,
  });
  const table = page.getByRole("region", { name: "Results", exact: true }).getByRole("table", { name: "Latest summary" });
  await expect(table.locator("caption")).toHaveText("Day 360");
});

test("hiding Properties series rescales the chart to the shown ones", async ({ page }) => {
  await page.goto("http://localhost:4173/");
  // varied-village is not in the example select, so open it as a file.
  await page.getByLabel("Open file", { exact: true }).setInputFiles({
    name: "varied-village.json",
    mimeType: "application/json",
    buffer: Buffer.from(await read("../../examples/varied-village.json")),
  });
  await expect(page.getByRole("region", { name: "Check result", exact: true })).toContainText("ready to run");
  const run = runRegion(page);
  await run.getByLabel("Run for", { exact: true }).fill("30");
  await run.getByLabel("Unit", { exact: true }).selectOption("days");
  await runButton(page).click();
  await expect(page.getByRole("region", { name: "Run status", exact: true })).toContainText("done");

  const results = page.getByRole("region", { name: "Results", exact: true });
  await results.getByLabel("Property statistic", { exact: true }).selectOption("mean");
  const figure = results.getByRole("figure", { name: "Properties", exact: true });
  const boxes = figure.getByRole("checkbox");
  const keep = ["household need (mean)", "household need_today (mean)"];

  const count = await boxes.count();
  expect(count).toBeGreaterThan(2);
  for (let i = 0; i < count; i++) await expect(boxes.nth(i)).toBeChecked();
  for (const label of keep) await expect(figure.getByRole("checkbox", { name: label, exact: true })).toBeChecked();

  const hidden = [];
  for (let i = 0; i < count; i++) {
    const label = (await boxes.nth(i).evaluate((el) => el.labels[0].textContent)).trim();
    if (keep.includes(label)) continue;
    await boxes.nth(i).uncheck();
    hidden.push(label);
  }
  const legend = figure.locator(".u-legend");
  for (const label of keep) await expect(legend).toContainText(label);
  for (const label of hidden) await expect(legend, label).not.toContainText(label);

  const table = results.getByRole("table", { name: "Latest summary" });
  const latest = async (label) =>
    Number(
      await table
        .getByRole("row")
        .filter({ has: page.getByRole("cell", { name: label, exact: true }) })
        .getByRole("cell")
        .nth(1)
        .textContent(),
    );
  const today = await latest("household need_today (mean)");
  const caption = (await figure.locator("figcaption").textContent()).trim();
  const [, min, max] = caption.match(/^y from (\S+) to (\S+)$/);
  expect(Number(max)).toBeLessThan(10);
  expect(Number(max)).toBeGreaterThanOrEqual(today);
  expect(Number(min)).toBeLessThanOrEqual(today);
});
