// Loose, like Manifest; Null and Reference are not editable here yet.
export type ValueType = "Boolean" | "String" | { Integer: object } | { Float: object } | { Enumeration: { allowed: string[] } };
export type Value = Record<string, unknown>;
export type Parsed = { value: Value } | { error: string };

// A bare "Null" has no payload, so it shows as empty text.
export const valueToText = (value: Value | "Null"): string => (value === "Null" ? "" : String(Object.values(value)[0]));

// Range is not judged here: only the engine's check does that.
export const textToValue = (type: ValueType, text: string): Parsed => {
  if (type === "String") return { value: { String: text } };
  if (type === "Boolean") {
    return text === "true" || text === "false" ? { value: { Boolean: text === "true" } } : { error: "Enter true or false." };
  }
  if ("Integer" in type) {
    return /^-?\d+$/.test(text) ? { value: { Integer: BigInt(text) } } : { error: "Enter a whole number." };
  }
  if ("Float" in type) {
    const n = Number(text);
    return text.trim() !== "" && Number.isFinite(n) ? { value: { Float: n } } : { error: "Enter a number." };
  }
  return type.Enumeration.allowed.includes(text)
    ? { value: { Enumeration: text } }
    : { error: `Choose one of: ${type.Enumeration.allowed.join(", ")}.` };
};
