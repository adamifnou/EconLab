import { describe, expect, it } from "vitest";
import { textToValue, valueToText } from "./values";

const whole = { Integer: { min: 0n, max: null } };
const decimal = { Float: { min: null, max: null } };
const choice = { Enumeration: { allowed: ["day", "week"] } };

describe("typed text to manifest value and back", () => {
  it("reads a whole number exactly, including i64::MAX", () => {
    expect(textToValue(whole, "9223372036854775807")).toEqual({
      value: { Integer: 9223372036854775807n },
    });
    expect(textToValue(whole, "-3")).toEqual({ value: { Integer: -3n } });
  });

  it("refuses a decimal or words where a whole number goes", () => {
    expect(textToValue(whole, "3.5")).toHaveProperty("error");
    expect(textToValue(whole, "abc")).toHaveProperty("error");
    expect(textToValue(whole, "")).toHaveProperty("error");
  });

  it("does not judge range: that is the engine's check", () => {
    expect(textToValue(whole, "-3")).toEqual({ value: { Integer: -3n } });
    const bounded = { Integer: { min: 0n, max: 10n } };
    expect(textToValue(bounded, "99")).toEqual({ value: { Integer: 99n } });
  });

  it("reads a decimal as a number and never rounds it", () => {
    expect(textToValue(decimal, "0.1")).toEqual({ value: { Float: 0.1 } });
    expect(textToValue(decimal, "2")).toEqual({ value: { Float: 2 } });
    const v = (textToValue(decimal, "0.30000000000000004") as any).value;
    expect(v).toEqual({ Float: 0.30000000000000004 });
    expect(valueToText(v)).toBe("0.30000000000000004");
    expect(textToValue(decimal, "abc")).toHaveProperty("error");
  });

  it("reads yes/no", () => {
    expect(textToValue("Boolean", "true")).toEqual({ value: { Boolean: true } });
    expect(textToValue("Boolean", "false")).toEqual({ value: { Boolean: false } });
    expect(textToValue("Boolean", "maybe")).toHaveProperty("error");
    expect(valueToText({ Boolean: true })).toBe("true");
  });

  it("keeps text verbatim", () => {
    expect(textToValue("String", "  bread & jam ")).toEqual({
      value: { String: "  bread & jam " },
    });
    expect(valueToText({ String: "bread" })).toBe("bread");
  });

  it("accepts only an allowed choice", () => {
    expect(textToValue(choice, "week")).toEqual({ value: { Enumeration: "week" } });
    expect(textToValue(choice, "year")).toHaveProperty("error");
    expect(valueToText({ Enumeration: "day" })).toBe("day");
  });

  it("shows whole numbers as digits", () => {
    expect(valueToText({ Integer: 9223372036854775807n })).toBe("9223372036854775807");
    expect(valueToText({ Integer: 8n })).toBe("8");
    expect(valueToText({ Float: 0.1 })).toBe("0.1");
  });

  it("shows the bare Null value as empty text", () => {
    expect(valueToText("Null" as any)).toBe("");
  });
});
