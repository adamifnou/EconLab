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

// Each example, with the name the page shows and the file Save gives it.
const examples = [
  { file: "first-village.json", name: "village" },
  { file: "growth-village.json", name: "village" },
  { file: "wheat-village.json", name: "wheat village" },
];
const example = (file) => readFile(new URL(`../../examples/${file}`, import.meta.url), "utf8");

async function saved(page) {
  const download = page.waitForEvent("download");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  const file = await download;
  return { name: file.suggestedFilename(), bytes: await readFile(await file.path(), "utf8") };
}

// varied-village is not in the example select, so it is opened as a file.
test("opening varied-village.json as a file and saving gives the same bytes", async ({ page }) => {
  await page.goto("http://localhost:4173/");
  await page.getByLabel("Open file", { exact: true }).setInputFiles({
    name: "varied-village.json",
    mimeType: "application/json",
    buffer: Buffer.from(await example("varied-village.json")),
  });
  await expect(page.getByRole("region", { name: "Check result", exact: true })).toContainText("ready to run");

  const { bytes } = await saved(page);
  expect(bytes).toBe(await example("varied-village.json"));
});

for (const { file, name: exampleName } of examples) {
  test(`opening ${file} and saving gives the same bytes`, async ({ page }) => {
    await page.goto("http://localhost:4173/");
    await page.getByLabel("Open example", { exact: true }).selectOption(file);
    await expect(page.getByLabel("Name", { exact: true })).toHaveValue(exampleName);

    const { name, bytes } = await saved(page);
    expect(name).toBe(`${exampleName}.json`);
    expect(bytes).toBe(await example(file));
  });
}

test("opening a file with rules and saving gives the same bytes", async ({ page }) => {
  const text = await readFile(
    new URL("../fixtures/first-village-with-rules.json", import.meta.url),
    "utf8",
  );
  expect(text).toContain('"rules"');

  await page.goto("http://localhost:4173/");
  await page.getByLabel("Open file", { exact: true }).setInputFiles({
    name: "rules.json",
    mimeType: "application/json",
    buffer: Buffer.from(text),
  });
  await expect(page.getByLabel("Name", { exact: true })).toHaveValue("village");

  expect((await saved(page)).bytes).toBe(text);
});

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
// A verdict only counts once the pending check has finished, so a stale one cannot pass.
const settled = (page) => expect(checkResult(page)).not.toHaveAttribute("aria-busy", "true");
const ready = async (page) => {
  await settled(page);
  await expect(checkResult(page)).toContainText("ready to run");
};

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
  await ready(page);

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

// Behaviour 10: every section of the form is reachable without typing JSON. Added items start
// with whatever default name the page picks, so tests rename the newly added one (the last of its
// kind) before looking for its group.
const openNew = async (page) => {
  await page.goto("http://localhost:4173/");
  await expect(page.getByLabel("Name", { exact: true })).toHaveValue("untitled");
};
const openExample = async (page, file) => {
  await page.goto("http://localhost:4173/");
  await page.getByLabel("Open example", { exact: true }).selectOption(file);
  await expect(page.getByLabel("Name", { exact: true })).toHaveValue("village");
};
const button = (scope, name) => scope.getByRole("button", { name, exact: true });
const group = (page, name) => page.getByRole("group", { name, exact: true });

test("categories are ticked as absent and unticking removes one from the saved file", async ({
  page,
}) => {
  await openNew(page);
  await expect(page.getByLabel("Finance absent", { exact: true })).toBeChecked();

  await page.getByLabel("Finance absent", { exact: true }).uncheck();

  const { absent } = await savedJson(page);
  expect(absent).not.toContain("Finance");
  expect(absent).toHaveLength(8);
});

test("entity types and their properties can be added, renamed, retyped and removed", async ({
  page,
}) => {
  await openNew(page);
  await button(page, "Add entity type").click();
  await page.getByLabel("Entity type name", { exact: true }).last().fill("farm");
  const farm = group(page, "Entity type farm");
  await button(farm, "Add property").click();
  await farm.getByLabel("Property name", { exact: true }).last().fill("yield");
  await farm.getByLabel("Value type", { exact: true }).last().selectOption("Boolean");

  let saved1 = await savedJson(page);
  expect(saved1.entity_types.map((t) => t.name)).toEqual(["farm"]);
  expect(saved1.entity_types[0].properties.map((p) => [p.name, p.value_type])).toEqual([
    ["yield", "Boolean"],
  ]);

  await button(farm, "Remove property yield").click();
  saved1 = await savedJson(page);
  expect(saved1.entity_types[0].properties).toEqual([]);
});

test("renaming an entity type renames the starting groups that use it; removing one drops it", async ({
  page,
}) => {
  await openExample(page, "first-village.json");
  await group(page, "Entity type household")
    .getByLabel("Entity type name", { exact: true })
    .fill("family");

  let m = await savedJson(page);
  expect(m.entity_types.map((t) => t.name)).toEqual(["family", "bakery"]);
  expect(m.initial.map((g) => g.entity_type)).toEqual(["family", "bakery"]);

  await button(page, "Remove entity type bakery").click();
  m = await savedJson(page);
  expect(m.entity_types.map((t) => t.name)).toEqual(["family"]);
});

test("a resource can be added with its unit, nature and flags, then removed", async ({ page }) => {
  await openNew(page);
  await button(page, "Add resource").click();
  await page.getByLabel("Resource name", { exact: true }).last().fill("wheat");
  const wheat = group(page, "Resource wheat");
  await wheat.getByLabel("Unit", { exact: true }).fill("kg");
  await wheat.getByLabel("Nature", { exact: true }).selectOption("Durable");
  await wheat.getByLabel("Storable", { exact: true }).setChecked(true);
  await wheat.getByLabel("Transformable", { exact: true }).setChecked(false);
  await wheat.getByLabel("Transferable", { exact: true }).setChecked(true);
  await wheat.getByLabel("Location dependent", { exact: true }).setChecked(true);

  let m = await savedJson(page);
  expect(m.resources).toEqual([
    {
      name: "wheat",
      unit: "kg",
      nature: "Durable",
      storable: true,
      transformable: false,
      transferable: true,
      location_dependent: true,
    },
  ]);

  await button(wheat, "Remove resource wheat").click();
  m = await savedJson(page);
  expect(m.resources).toEqual([]);
});

test("a starting group is added with entity type, count, property value and stock, then removed", async ({
  page,
}) => {
  await openExample(page, "first-village.json");
  await button(page, "Add starting group").click();
  const added = group(page, "Starting group 3");
  await added.getByLabel("Entity type", { exact: true }).selectOption("household");
  await added.getByLabel("Count", { exact: true }).fill("4");
  await added.getByLabel("need", { exact: true }).fill("5");
  await button(added, "Add stock").click();
  await added.getByLabel("Stock resource", { exact: true }).selectOption("bread");
  await added.getByLabel("bread", { exact: true }).fill("7");

  let m = await savedJson(page);
  expect(m.initial).toHaveLength(3);
  expect(m.initial[2].entity_type).toBe("household");
  expect(m.initial[2].count).toBe(4);
  expect(m.initial[2].values).toContainEqual(["need", { Integer: 5 }]);
  expect(m.initial[2].stocks).toEqual([["bread", 7]]);

  await button(page, "Remove starting group 3").click();
  m = await savedJson(page);
  expect(m.initial).toHaveLength(2);
});

test("the calendar unit and periods are edited, and the phases are shown but not editable", async ({
  page,
}) => {
  await openNew(page);
  await page.getByLabel("Calendar unit", { exact: true }).fill("week");
  await button(page, "Add period").click();
  await page.getByLabel("Period name", { exact: true }).last().fill("month");
  await page.getByLabel("Length", { exact: true }).last().fill("4");

  let m = await savedJson(page);
  expect(m.calendar).toEqual({ unit: "week", periods: [{ name: "month", ticks: 4 }] });

  await button(page, "Remove period month").click();
  m = await savedJson(page);
  expect(m.calendar.periods).toEqual([]);

  await expect(
    page.getByRole("list", { name: "Phases", exact: true }).getByRole("listitem"),
  ).toHaveText([
    "demographics",
    "policy",
    "information",
    "planning",
    "production",
    "allocation",
    "settlement",
    "insolvency",
  ]);
  await expect(page.getByLabel(/phase/i)).toHaveCount(0);
});

test("an edited example saves, reopens with its changes, and is ready to run", async ({
  page,
}) => {
  await openExample(page, "first-village.json");
  await ready(page);

  await moduleGroup(page, "recipe").getByLabel("good_per_batch", { exact: true }).fill("2");
  await button(page, "Add starting group").click();
  const added = group(page, "Starting group 3");
  await added.getByLabel("Entity type", { exact: true }).selectOption("household");
  await added.getByLabel("Count", { exact: true }).fill("2");
  for (const [name, value] of [["need", "3"], ["hours", "8"], ["wanted", "0"], ["urgent", "0"], ["unmet", "0"]]) {
    await added.getByLabel(name, { exact: true }).fill(value);
  }
  await ready(page);

  const { bytes } = await saved(page);
  await button(page, "New").click();
  await page.getByLabel("Open file", { exact: true }).setInputFiles({
    name: "village.json",
    mimeType: "application/json",
    buffer: Buffer.from(bytes),
  });

  await expect(moduleGroup(page, "recipe").getByLabel("good_per_batch", { exact: true })).toHaveValue("2");
  await expect(group(page, "Starting group 3").getByLabel("Count", { exact: true })).toHaveValue("2");
  await ready(page);
  expect((await saved(page)).bytes).toBe(bytes);
});


test("right after a change the Check result is busy and shows no old verdict, then settles", async ({
  page,
}) => {
  await openExample(page, "first-village.json");
  await ready(page);

  await button(page, "Remove module subsistence").click();

  await expect(checkResult(page)).toHaveAttribute("aria-busy", "true");
  await expect(checkResult(page)).not.toContainText("ready to run");
  await settled(page);
  await expect(checkResult(page)).toContainText("economy");
});

test("a refused module looks different from one that is not", async ({ page }) => {
  await openExample(page, "first-village.json");
  await button(page, "Remove module subsistence").click();
  await expect(checkResult(page)).toContainText("economy");
  await settled(page);

  const look = (id) =>
    moduleGroup(page, id).evaluate((el) => {
      const c = getComputedStyle(el);
      return { outline: c.outlineStyle, border: c.borderTopColor, width: c.borderTopWidth };
    });
  const refused = await look("administrative_allocation");
  const fine = await look("recipe");
  expect(
    refused.outline !== "none" || refused.border !== fine.border || refused.width !== fine.width,
  ).toBe(true);
});

test("a refusal naming the model marks the Model section", async ({ page }) => {
  await openExample(page, "first-village.json");
  await page.getByLabel("Name", { exact: true }).fill("");
  await expect(checkResult(page)).toContainText("the model needs a name");
  await expect(page.getByRole("region", { name: "Model", exact: true })).toHaveAttribute(
    "aria-invalid",
    "true",
  );
});

test("a refusal naming a category marks that category's checkbox", async ({ page }) => {
  await openNew(page);
  await page.getByLabel("Finance absent", { exact: true }).uncheck();
  await expect(checkResult(page)).toContainText(
    "category Finance is neither used by a listed module nor declared absent",
  );
  await expect(page.getByLabel("Finance absent", { exact: true })).toHaveAttribute(
    "aria-invalid",
    "true",
  );
  await expect(page.getByLabel("Information absent", { exact: true })).not.toHaveAttribute(
    "aria-invalid",
    "true",
  );
});

test("a seed that is not a whole number shows an alert and is not saved", async ({ page }) => {
  await openNew(page);
  await page.getByLabel("Seed", { exact: true }).fill("1.5");

  await expect(page.getByRole("alert")).toBeVisible();
  expect((await savedJson(page)).seed).toBe(1);
});

test("starting-group values the entity type no longer has stay visible and can be removed", async ({
  page,
}) => {
  await openExample(page, "first-village.json");
  const first = group(page, "Starting group 1");
  await first.getByLabel("Entity type", { exact: true }).selectOption("bakery");

  for (const name of ["need", "hours", "wanted", "unmet"]) {
    await expect(button(first, `Remove value ${name}`)).toBeVisible();
  }
  for (const name of ["need", "hours", "wanted", "unmet"]) {
    await button(first, `Remove value ${name}`).click();
  }
  expect((await savedJson(page)).initial[0].values).toEqual([]);
});

test("a parameter the catalogue does not list is shown, refused, and removable", async ({
  page,
}) => {
  const manifest = JSON.parse(await example("first-village.json"));
  manifest.modules[1].parameters.push(["bogus", { Integer: 1 }]);
  await page.goto("http://localhost:4173/");
  await page.getByLabel("Open file", { exact: true }).setInputFiles({
    name: "bogus.json",
    mimeType: "application/json",
    buffer: Buffer.from(JSON.stringify(manifest, null, 2)),
  });

  const recipe = moduleGroup(page, "recipe");
  await expect(button(recipe, "Remove parameter bogus")).toBeVisible();
  await settled(page);
  await expect(checkResult(page)).not.toContainText("ready to run");

  await button(recipe, "Remove parameter bogus").click();
  await ready(page);
});

test("typing a new entity type's name one key at a time never moves the groups of an existing type", async ({
  page,
}) => {
  await openExample(page, "growth-village.json");
  const before = (await savedJson(page)).initial.map((g) => g.entity_type);
  expect(before).toContain("bakery");

  await button(page, "Add entity type").click();
  const name = page.getByLabel("Entity type name", { exact: true }).last();
  await name.fill("");
  await name.pressSequentially("bakeryx");

  const m = await savedJson(page);
  expect(m.entity_types.at(-1).name).toBe("bakeryx");
  expect(m.initial.map((g) => g.entity_type)).toEqual(before);
});

test("renaming bakery to households key by key moves its group only when the edit is finished", async ({
  page,
}) => {
  await openExample(page, "first-village.json");
  const name = page.getByLabel("Entity type name", { exact: true }).nth(1);
  await expect(name).toHaveValue("bakery");

  await name.fill("");
  await name.pressSequentially("households");
  await name.press("Tab");

  const m = await savedJson(page);
  expect(m.entity_types.map((t) => t.name)).toEqual(["household", "households"]);
  expect(m.initial.map((g) => g.entity_type)).toEqual(["household", "households"]);
});

test("the description of an opened example is shown and saved as village.md", async ({ page }) => {
  await openExample(page, "first-village.json");

  const description = page.getByRole("region", { name: "Description", exact: true });
  await expect(description).toContainText("## 1. Purpose and patterns");
  await expect(description).toContainText("subsistence v2");

  const download = page.waitForEvent("download");
  await page.getByRole("button", { name: "Save description", exact: true }).click();
  const file = await download;
  expect(file.suggestedFilename()).toBe("village.md");
  const expected = await readFile(new URL("../../docs/models/first-village.md", import.meta.url), "utf8");
  expect(await readFile(await file.path(), "utf8")).toBe(expected);
});
