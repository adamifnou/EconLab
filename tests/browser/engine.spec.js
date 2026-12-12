import { readFile } from "node:fs/promises";
import { test, expect } from "@playwright/test";
import { callEngine, openEngine } from "./engine_page.js";

const examples = ["first-village.json", "growth-village.json"];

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
    expect(Object.keys(module).sort()).toEqual(
      ["categories", "conflicts", "id", "parameters", "provides", "requires", "version"].sort(),
    );
    for (const parameter of module.parameters) {
      expect(Object.keys(parameter).sort()).toEqual(["default", "name", "unit", "value_type"]);
    }
  }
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
