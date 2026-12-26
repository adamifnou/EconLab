import { readFile } from "node:fs/promises";
import { test, expect } from "@playwright/test";
import { callEngine, openEngine } from "./engine_page.js";

const examples = ["first-village.json", "growth-village.json", "varied-village.json"];

const example = (file) => readFile(new URL(`../../examples/${file}`, import.meta.url), "utf8");

test.beforeEach(async ({ page }) => {
  await openEngine(page);
});

test("catalogue() describes every module the examples use", async ({ page }) => {
  const catalogue = JSON.parse(await callEngine(page, "catalogue"));
  const ids = catalogue.map((module) => module.id);
  expect(ids.length).toBeGreaterThan(0);
  expect(new Set(ids).size).toBe(ids.length);
  for (const module of catalogue) {
    const { repeatable, ...kept } = module;
    // Written only when true.
    expect([undefined, true]).toContain(repeatable);
    expect(Object.keys(kept).sort()).toEqual(
      ["categories", "conflicts", "description", "id", "parameters", "provides", "requires", "version"].sort(),
    );
    for (const field of ["inputs", "outputs", "constraints", "information", "randomness", "failure", "rule", "source"]) {
      expect(module.description[field].trim(), `${module.id} ${field}`).not.toBe("");
    }
    for (const parameter of module.parameters) {
      const { per_agent, ...rest } = parameter;
      expect(Object.keys(rest).sort()).toEqual(["default", "name", "unit", "value_type"]);
      // Written only when true.
      expect([undefined, true]).toContain(per_agent);
    }
  }
  expect(catalogue.find((module) => module.id === "snapshot").repeatable).toBe(true);
  for (const file of examples) {
    for (const used of JSON.parse(await example(file)).modules) {
      expect(ids).toContain(used.id);
    }
  }
});

for (const file of examples) {
  test(`check() accepts ${file}`, async ({ page }) => {
    const result = JSON.parse(await callEngine(page, "check", await example(file)));
    expect(result).toEqual({ ok: true });
  });
}

test("check() refuses text with no format, saying the file is at fault", async ({ page }) => {
  const result = JSON.parse(await callEngine(page, "check", '{"name": "x"}'));
  expect(result).toEqual({
    ok: false,
    stage: "file",
    message: 'the file has no "format" field with a whole number',
  });
});

test("check() refuses a format it does not read", async ({ page }) => {
  const result = JSON.parse(await callEngine(page, "check", '{"format": 2}'));
  expect(result).toEqual({
    ok: false,
    stage: "file",
    message: "manifest format 2 is not supported: this engine reads format 1",
  });
});

test("check() refuses an economy that cannot start, saying the economy is at fault", async ({
  page,
}) => {
  const manifest = JSON.parse(await example("first-village.json"));
  manifest.modules[0].id = "nonexistent";
  const result = JSON.parse(await callEngine(page, "check", JSON.stringify(manifest)));
  expect(result).toEqual({
    ok: false,
    stage: "economy",
    message: "module nonexistent is not in the catalogue",
  });
});

for (const file of examples) {
  test(`tidy() returns ${file} unchanged`, async ({ page }) => {
    const text = await example(file);
    expect(await callEngine(page, "tidy", text)).toBe(text);
  });
}

test("tidy() refuses broken text exactly as check() does", async ({ page }) => {
  const broken = '{"format": 2}';
  const refusal = await callEngine(page, "check", broken);
  expect(JSON.parse(refusal).ok).toBe(false);
  expect(JSON.parse(await callEngine(page, "tidy", broken))).toEqual(JSON.parse(refusal));
});

test("Run steps first-village.json for 30 days and ends on the committed summary", async ({
  page,
}) => {
  const text = await example("first-village.json");
  const run = await page.evaluate(async (text) => {
    const mod = await import("/pkg/econlab_wasm.js");
    await mod.default();
    const run = new mod.Run(text);
    const summaries = run.step(30);
    return { summaries, tick: run.tick(), error: run.error() ?? null };
  }, text);

  const summaries = JSON.parse(run.summaries);
  expect(summaries.map((s) => s.tick)).toEqual(Array.from({ length: 30 }, (_, i) => i + 1));
  const expected = JSON.parse(
    await readFile(new URL("../fixtures/first-village-day-30.json", import.meta.url), "utf8"),
  );
  expect(summaries[29]).toEqual(expected);
  expect(run.tick).toBe(30);
  expect(run.error).toBeNull();
});

test("new Run() with broken text throws the check refusal", async ({ page }) => {
  const broken = '{"format": 2}';
  const refusal = await callEngine(page, "check", broken);
  const thrown = await page.evaluate(async (text) => {
    const mod = await import("/pkg/econlab_wasm.js");
    await mod.default();
    try {
      new mod.Run(text);
    } catch (e) {
      return String(e?.message ?? e);
    }
    return null;
  }, broken);
  expect(JSON.parse(thrown)).toEqual(JSON.parse(refusal));
});
