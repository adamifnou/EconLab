import { describe, expect, it } from "vitest";
import { toSeries } from "./series";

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

const values = (out: ReturnType<typeof toSeries>, label: string) =>
  out.series.find((s) => s.label === label)?.values;

describe("summaries to chart series", () => {
  it("has the ticks on x and one series per living type and per stock", () => {
    const out = toSeries([day1, day2], "sum");
    expect(out.ticks).toEqual([1, 2]);
    expect(values(out, "living household")).toEqual([3, 2]);
    expect(values(out, "living firm")).toEqual([1, 1]);
    expect(values(out, "stock bread")).toEqual([5, 8]);
    expect(values(out, "stock wheat")).toEqual([7, 4]);
  });

  it("charts a property's sum or its mean, as chosen", () => {
    expect(values(toSeries([day1, day2], "sum"), "household money (sum)")).toEqual([21, 24]);
    expect(values(toSeries([day1, day2], "mean"), "household money (mean)")).toEqual([10.5, 12]);
  });
});
