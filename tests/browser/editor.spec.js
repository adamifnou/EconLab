import { execFileSync } from "node:child_process";
import { readFile } from "node:fs/promises";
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
  await expect(page.getByLabel("Name", { exact: true })).toHaveValue("untitled");
  await expect(page.getByLabel("Seed", { exact: true })).toHaveValue("1");
  await expect(page.getByRole("region", { name: "Check result", exact: true })).toContainText("ready to run");
});

const examples = ["first-village.json", "growth-village.json"];
const example = (file) => readFile(new URL(`../../examples/${file}`, import.meta.url), "utf8");

async function saved(page) {
  const download = page.waitForEvent("download");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  const file = await download;
  return { name: file.suggestedFilename(), bytes: await readFile(await file.path(), "utf8") };
}

for (const file of examples) {
  test(`opening ${file} and saving gives the same bytes`, async ({ page }) => {
    await page.goto("http://localhost:4173/");
    await page.getByLabel("Open example", { exact: true }).selectOption(file);
    await expect(page.getByLabel("Name", { exact: true })).toHaveValue("village");

    const { name, bytes } = await saved(page);
    expect(name).toBe("village.json");
    expect(bytes).toBe(await example(file));
  });
}

test("a file with i64::MAX and u64::MAX is saved back exactly", async ({ page }) => {
  const text = (await example("first-village.json"))
    .replace('"Integer": 3\n', '"Integer": 9223372036854775807\n')
    .replace('"seed": 1\n', '"seed": 18446744073709551615\n');
  expect(text).toContain("9223372036854775807");
  expect(text).toContain("18446744073709551615");

  await page.goto("http://localhost:4173/");
  await page.getByLabel("Open file", { exact: true }).setInputFiles({
    name: "big.json",
    mimeType: "application/json",
    buffer: Buffer.from(text),
  });
  await expect(page.getByLabel("Seed", { exact: true })).toHaveValue("18446744073709551615");

  expect((await saved(page)).bytes).toBe(text);
});

test("New after opening something goes back to the new model", async ({ page }) => {
  await page.goto("http://localhost:4173/");
  await page.getByLabel("Open example", { exact: true }).selectOption("first-village.json");
  await expect(page.getByLabel("Name", { exact: true })).toHaveValue("village");

  await page.getByRole("button", { name: "New", exact: true }).click();
  await expect(page.getByLabel("Name", { exact: true })).toHaveValue("untitled");
  await expect(page.getByLabel("Seed", { exact: true })).toHaveValue("1");
});

const checkResult = (page) => page.getByRole("region", { name: "Check result", exact: true });

test("a file that is not JSON is refused at the file stage with its line and column, and opens nothing", async ({
  page,
}) => {
  await page.goto("http://localhost:4173/");
  await page.getByLabel("Open example", { exact: true }).selectOption("first-village.json");
  await expect(page.getByLabel("Name", { exact: true })).toHaveValue("village");

  await page.getByLabel("Open file", { exact: true }).setInputFiles({
    name: "broken.json",
    mimeType: "application/json",
    buffer: Buffer.from('{\n  "format": 1,\n  oops'),
  });

  await expect(checkResult(page)).toContainText("file");
  await expect(checkResult(page)).toContainText("this is not JSON");
  await expect(checkResult(page)).toContainText("line 3, column");
  await expect(page.getByLabel("Name", { exact: true })).toHaveValue("village");
});

test("removing a module another one needs shows the economy refusal within a second and marks that module", async ({
  page,
}) => {
  await page.goto("http://localhost:4173/");
  await page.getByLabel("Open example", { exact: true }).selectOption("first-village.json");
  await expect(checkResult(page)).toContainText("ready to run");

  await page.getByRole("button", { name: "Remove module subsistence", exact: true }).click();

  await expect(checkResult(page)).toContainText("economy", { timeout: 1000 });
  await expect(checkResult(page)).toContainText(
    "module administrative_allocation requires interface household_demand version 2, which no earlier module provides",
    { timeout: 1000 },
  );
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
  await expect(
    page.getByRole("group", { name: "Module administrative_allocation", exact: true }),
  ).toHaveAttribute("aria-invalid", "true");
  await expect(
    page.getByRole("group", { name: "Module recipe", exact: true }),
  ).not.toHaveAttribute("aria-invalid", "true");
});

// The catalogue today has no parameter with a unit, a yes/no, a choice or a decimal, so the
// page's rendering of those is covered by the Vitest tests of values.ts only.
const moduleGroup = (page, id) =>
  page.getByRole("group", { name: `Module ${id}`, exact: true });
const savedJson = async (page) => JSON.parse((await saved(page)).bytes);

test("a module added from the catalogue shows its parameters with the catalogue defaults", async ({
  page,
}) => {
  await page.goto("http://localhost:4173/");
  await page.getByLabel("Add module", { exact: true }).selectOption("subsistence");
  await page.getByRole("button", { name: "Add", exact: true }).click();

  const group = moduleGroup(page, "subsistence");
  await expect(group).toBeVisible();
  await expect(group.getByLabel("reserve", { exact: true })).toHaveValue("0");
  await expect(group.getByLabel("household", { exact: true })).toHaveValue("");
});

test("a whole-number parameter is edited, saved exactly, and restored by Use default", async ({
  page,
}) => {
  await page.goto("http://localhost:4173/");
  await page.getByLabel("Add module", { exact: true }).selectOption("subsistence");
  await page.getByRole("button", { name: "Add", exact: true }).click();
  const reserve = moduleGroup(page, "subsistence").getByLabel("reserve", { exact: true });

  await reserve.fill("9223372036854775807");
  const { bytes } = await saved(page);
  expect(bytes).toContain('"reserve",\n          {\n            "Integer": 9223372036854775807\n');

  await moduleGroup(page, "subsistence")
    .getByRole("button", { name: "Use default for reserve", exact: true })
    .click();
  await expect(reserve).toHaveValue("0");
});

test("modules move up and down and the order is saved", async ({ page }) => {
  await page.goto("http://localhost:4173/");
  await page.getByLabel("Open example", { exact: true }).selectOption("first-village.json");
  const order = async () => (await savedJson(page)).modules.map((m) => m.id);
  expect(await order()).toEqual(["subsistence", "recipe", "administrative_allocation"]);

  await page.getByRole("button", { name: "Move module recipe up", exact: true }).click();
  expect(await order()).toEqual(["recipe", "subsistence", "administrative_allocation"]);

  await page.getByRole("button", { name: "Move module subsistence down", exact: true }).click();
  expect(await order()).toEqual(["recipe", "administrative_allocation", "subsistence"]);
});

test("a refusal naming a parameter marks that parameter's input", async ({ page }) => {
  await page.goto("http://localhost:4173/");
  await page.getByLabel("Open example", { exact: true }).selectOption("first-village.json");
  const group = moduleGroup(page, "recipe");

  await group.getByLabel("labour_per_batch", { exact: true }).fill("0");

  await expect(group.getByLabel("labour_per_batch", { exact: true })).toHaveAttribute(
    "aria-invalid",
    "true",
  );
  await expect(group.getByLabel("good_per_batch", { exact: true })).not.toHaveAttribute(
    "aria-invalid",
    "true",
  );
});
