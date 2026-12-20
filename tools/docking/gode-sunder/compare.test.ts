import { describe, expect, it } from "vitest";
import { fingerprint, verdict } from "./compare.ts";

const event = (amount: number) => ({
  scenario: "zi_c", seed: 1, tick: 1, kind: "trade", related: [0, 1],
  changes: [[0, "money", -amount], [1, "money", amount]],
});
const output = (amount: number, environment = "native a") => ({
  metadata: { environment, engine: "0.1.0" },
  rows: [],
  events: [event(amount), event(amount + 1)],
});

describe("fingerprint", () => {
  it("is a deterministic SHA-256 hex digest", () => {
    const a = fingerprint([output(7), output(9)]);
    expect(a).toMatch(/^[0-9a-f]{64}$/);
    expect(fingerprint([output(7), output(9)])).toBe(a);
  });

  it("changes when one change amount changes", () => {
    expect(fingerprint([output(7), output(10)])).not.toBe(fingerprint([output(7), output(9)]));
  });

  it("ignores everything but the events arrays", () => {
    const other = { ...output(7, "wasm b"), rows: [{ x: 1 }], note: "different" };
    other.metadata.engine = "9.9.9";
    expect(fingerprint([other, output(9)])).toBe(fingerprint([output(7), output(9)]));
  });

  it("depends on the order of the outputs", () => {
    expect(fingerprint([output(9), output(7)])).not.toBe(fingerprint([output(7), output(9)]));
  });
});

const market = (n: number, s2 = true, s4 = true, transcription = true) => ({
  market: n, s2: { pass: s2 }, s4: { pass: s4 }, transcription: { pass: transcription },
});

describe("verdict", () => {
  it("passes when every gate passes and the fingerprint matches", () => {
    const r = verdict([1, 2, 3, 4, 5].map((n) => market(n)), { fingerprint: "abc", expected: "abc" });
    expect(r).toEqual({ pass: true, failures: [] });
  });

  it("names each failed gate with its market", () => {
    const results = [market(1), market(2, true, false), market(3, false), market(4, true, true, false), market(5)];
    const r = verdict(results, { fingerprint: "abc", expected: "abc" });
    expect(r.pass).toBe(false);
    expect([...r.failures].sort()).toEqual(["market 2 S4", "market 3 S2", "market 4 transcription"]);
  });

  it("names the fingerprint when it differs", () => {
    const r = verdict([market(1)], { fingerprint: "abc", expected: "abd" });
    expect(r).toEqual({ pass: false, failures: ["fingerprint"] });
  });

  it("reports gate and fingerprint failures together", () => {
    const r = verdict([market(2, false)], { fingerprint: "x", expected: "y" });
    expect([...r.failures].sort()).toEqual(["fingerprint", "market 2 S2"]);
    expect(r.pass).toBe(false);
  });
});
