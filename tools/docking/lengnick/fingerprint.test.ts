import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { checkFingerprint, experimentFor, hashRows, parseFingerprints } from "./fingerprint.ts";

// Ticket 43, Decision 9: `main/0` is fingerprinted at 120 months (npm run check) and at
// 1,000 + 6,000 = 7,000 months (npm run check:fingerprint, its own CI job). A month is 21 days
// (protocol 2.3); the label's seeds are protocol 6.2's, and seed i = 0 is the first.
const MAIN = new URL("../../../docs/docking/lengnick-2013/experiments/main/0.json", import.meta.url);
const main = () => JSON.parse(readFileSync(MAIN, "utf8"));

describe("experimentFor", () => {
  it("cuts main to seed 0 and 21 days a month, keeping everything else", () => {
    const file = main();
    const cut = experimentFor(file, 120);
    expect(cut.days).toBe(21 * 120);
    expect(cut.seeds).toEqual([file.seeds[0]]);
    expect({ ...cut, days: 0, seeds: [] }).toEqual({ ...file, days: 0, seeds: [] });
    expect(experimentFor(file, 7000).days).toBe(147_000);
  });

  it("does not change the experiment it is given", () => {
    const file = main();
    const before = JSON.stringify(file);
    experimentFor(file, 3);
    expect(JSON.stringify(file)).toBe(before);
  });

  it("refuses a month count that is not a whole number of at least 1", () => {
    for (const months of [0, -1, 1.5, Number.NaN]) {
      expect(() => experimentFor(main(), months)).toThrow(/months/);
    }
  });
});

const output = (value: number, environment = "native arm64-macos") => ({
  metadata: { environment, engine: "0.1.0" },
  rows: [{ scenario: "base", seed: 1, tick: 21, metric: "vacancies", value }],
  summaries: [],
});

describe("hashRows", () => {
  it("is a deterministic SHA-256 hex digest", () => {
    const a = hashRows(output(5));
    expect(a).toMatch(/^[0-9a-f]{64}$/);
    expect(hashRows(output(5))).toBe(a);
  });

  it("changes when one recorded value changes", () => {
    expect(hashRows(output(6))).not.toBe(hashRows(output(5)));
  });

  it("depends only on the rows, so the platform in the metadata cannot change it", () => {
    expect(hashRows(output(5, "native x86_64-linux"))).toBe(hashRows(output(5)));
  });
});

const A = "a".repeat(64);
const B = "b".repeat(64);

describe("parseFingerprints", () => {
  it("reads one `<months> <sha256>` entry per line, ignoring blank lines", () => {
    expect(parseFingerprints(`120 ${A}\n\n7000 ${B}\n`)).toEqual(new Map([[120, A], [7000, B]]));
  });
});

describe("checkFingerprint", () => {
  const committed = `120 ${A}\n7000 ${B}\n`;

  it("passes when the hash matches the entry for that many months", () => {
    expect(checkFingerprint(120, A, committed)).toEqual({ pass: true, message: expect.any(String) });
    expect(checkFingerprint(7000, B, committed).pass).toBe(true);
  });

  it("fails on a mismatch, naming the months, the expected and the actual hash", () => {
    const r = checkFingerprint(120, B, committed);
    expect(r.pass).toBe(false);
    for (const word of ["120", "mismatch", A, B]) expect(r.message).toContain(word);
  });

  it("fails when the file has no entry for that many months, naming them", () => {
    const r = checkFingerprint(240, A, committed);
    expect(r.pass).toBe(false);
    expect(r.message).toContain("240");
    expect(r.message).toMatch(/no entry|missing/);
  });
});

describe("the committed fingerprint file", () => {
  it("holds a SHA-256 for 120 months and for 7,000 months", () => {
    const text = readFileSync(new URL("./fingerprint.txt", import.meta.url), "utf8");
    const entries = parseFingerprints(text);
    for (const months of [120, 7000]) expect(entries.get(months)).toMatch(/^[0-9a-f]{64}$/);
  });
});
