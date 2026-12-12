import { describe, expect, it } from "vitest";
import { runLength } from "./run_length";

const calendar = {
  unit: "day",
  periods: [
    { name: "month", ticks: 30n },
    { name: "year", ticks: 360n },
  ],
};

describe("how many ticks to run", () => {
  it("runs n days as n ticks", () => {
    expect(runLength(calendar, 45, "days")).toBe(45);
  });

  it("runs n years as n times the calendar's year length, as a plain number", () => {
    expect(runLength(calendar, 2, "years")).toBe(720);
  });

  it("has no answer for years when the calendar names no year", () => {
    const noYear = { unit: "day", periods: [{ name: "month", ticks: 30n }] };
    expect(runLength(noYear, 2, "years")).toBeUndefined();
    expect(runLength(noYear, 5, "days")).toBe(5);
  });
});
