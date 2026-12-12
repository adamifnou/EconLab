import { describe, expect, it } from "vitest";
import { downsample } from "./downsample";

const range = (n: number) => Array.from({ length: n }, (_, i) => i);

describe("downsampling series for drawing", () => {
  it("leaves a series no longer than 2x the width unchanged", () => {
    const ticks = range(20);
    const ys = ticks.map((t) => t * 3);
    expect(downsample(ticks, [ys], 10)).toEqual({ ticks, values: [ys] });
  });

  it("keeps a spike inside a pixel column, at its own tick", () => {
    const ticks = range(1000);
    const ys = ticks.map(() => 0);
    ys[537] = 100;
    const out = downsample(ticks, [ys], 10);
    const at = out.ticks.indexOf(537);
    expect(at).toBeGreaterThanOrEqual(0);
    expect(out.values[0][at]).toBe(100);
  });

  it("returns at most 2x width points, in x order, all series sharing the same x", () => {
    const ticks = range(5000);
    const a = ticks.map((t) => Math.sin(t / 50));
    const b = ticks.map((t) => t % 7);
    const out = downsample(ticks, [a, b], 100);
    expect(out.ticks.length).toBeLessThanOrEqual(200);
    expect(out.ticks).toEqual([...out.ticks].sort((p, q) => p - q));
    expect(out.values).toHaveLength(2);
    expect(out.values[0]).toHaveLength(out.ticks.length);
    expect(out.values[1]).toHaveLength(out.ticks.length);
  });

  it("downsamples a 50-year daily series in under 100 ms", () => {
    const ticks = range(18250);
    const ys = ticks.map((t) => (t * 7919) % 1000);
    const start = performance.now();
    const out = downsample(ticks, [ys, ys, ys], 1000);
    expect(performance.now() - start).toBeLessThan(100);
    expect(out.ticks.length).toBeLessThanOrEqual(2000);
  });
});
