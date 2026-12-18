import { describe, expect, it } from "vitest";
import { downsample } from "./downsample";
import { toSeries, yRange } from "./series";

const day1 = {
  tick: 1,
  living: { household: 3, firm: 1 },
  properties: { household: { money: { mean: 10.5, sum: 21 } } },
  stocks: { bread: 5, wheat: 7 },
};
const day2 = {
  tick: 2,
  living: { household: 2, firm: 1 },
  properties: { household: { money: { mean: 12, sum: 24 } } },
  stocks: { bread: 8, wheat: 4 },
};

type Out = ReturnType<typeof toSeries>;
const values = (group: Out["living"], label: string) =>
  group.find((s) => s.label === label)?.values;

describe("summaries to chart series", () => {
  it("has the ticks on x and one series per living type and per stock, in their own groups", () => {
    const out = toSeries([day1, day2], "sum");
    expect(out.ticks).toEqual([1, 2]);
    expect(values(out.living, "living household")).toEqual([3, 2]);
    expect(values(out.living, "living firm")).toEqual([1, 1]);
    expect(values(out.stocks, "stock bread")).toEqual([5, 8]);
    expect(values(out.stocks, "stock wheat")).toEqual([7, 4]);
    expect(out.living).toHaveLength(2);
    expect(out.stocks).toHaveLength(2);
  });

  it("charts a property's sum or its mean, as chosen, in the properties group", () => {
    expect(values(toSeries([day1, day2], "sum").properties, "household money (sum)")).toEqual([21, 24]);
    expect(values(toSeries([day1, day2], "mean").properties, "household money (mean)")).toEqual([10.5, 12]);
    expect(toSeries([day1, day2], "sum").properties).toHaveLength(1);
  });

  it("groups by kind, not by name: an entity type called stock is only a property series", () => {
    const day = { tick: 1, living: { stock: 2 }, properties: { stock: { size: { mean: 1, sum: 2 } } }, stocks: {} };
    const out = toSeries([day], "sum");
    expect(out.stocks).toEqual([]);
    expect(out.properties.map((s) => s.label)).toEqual(["stock size (sum)"]);
    expect(out.living.map((s) => s.label)).toEqual(["living stock"]);
  });

  it("keeps type a's property 'b c' apart from type 'a b' with property c, even if the labels clash", () => {
    const day = {
      tick: 1,
      living: {},
      stocks: {},
      properties: { a: { "b c": { mean: 1, sum: 10 } }, "a b": { c: { mean: 2, sum: 20 } } },
    };
    const out = toSeries([day], "sum");
    expect(out.properties.map((s) => s.values).sort()).toEqual([[10], [20]]);
  });

  it("converts 18,250 growth-village-sized summaries and downsamples every group in under 250 ms (fastest of 3 runs)", () => {
    const types = ["household", "bakery", "bank", "state", "ages", "person"];
    const props = Array.from({ length: 10 }, (_, i) => `p${i}`);
    const summaries = Array.from({ length: 18250 }, (_, t) => ({
      tick: t + 1,
      living: Object.fromEntries(types.map((ty, i) => [ty, (t + i) % 97])),
      stocks: { bread: t % 31, labour: t % 17, capital: t % 5 },
      properties: Object.fromEntries(
        types.map((ty) => [ty, Object.fromEntries(props.map((p, j) => [p, { mean: (t * (j + 1)) % 89, sum: (t * (j + 2)) % 997 }]))]),
      ),
    }));
    const times: number[] = [];
    let out = toSeries([], "sum");
    for (let run = 0; run < 3; run++) {
      const start = performance.now();
      out = toSeries(summaries, "sum");
      for (const group of [out.living, out.stocks, out.properties]) {
        downsample(out.ticks, group.map((s) => s.values), 600);
      }
      times.push(performance.now() - start);
    }
    // The bar has room for slow shared CI runners; a real slowdown is several times, not 10%.
    expect(Math.min(...times)).toBeLessThan(250);
    expect(out.properties).toHaveLength(60);
  });
});

describe("yRange", () => {
  const series = [
    { label: "a", values: [3, null, 7] },
    { label: "b", values: [null, -2, 5] },
    { label: "huge", values: [1000, 2000, null] },
  ];

  it("spans only the shown series, ignoring nulls and hidden ones", () => {
    expect(yRange(series, new Set(["huge"]))).toEqual([-2, 7]);
    expect(yRange(series, new Set(["b", "huge"]))).toEqual([3, 7]);
    expect(yRange(series, new Set(["a", "b", "huge"]))).toBeUndefined();
  });
});
