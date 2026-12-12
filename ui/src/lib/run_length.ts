export type Calendar = { unit: string; periods: { name: string; ticks: bigint }[] };

/** Ticks to run for n days or n years; undefined when the calendar names no "year". */
export function runLength(calendar: Calendar, n: number, unit: "days" | "years"): number | undefined {
  if (unit === "days") return n;
  const year = calendar.periods.find((p) => p.name === "year");
  return year && n * Number(year.ticks);
}
