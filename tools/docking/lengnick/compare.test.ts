import { createReadStream, readFileSync } from "node:fs";
import { Readable } from "node:stream";
import { gunzipSync, createGunzip } from "node:zlib";
import { describe, expect, test } from "vitest";
import { readRows } from "./compare.ts";
import { hashRows, parseFingerprints } from "./fingerprint.ts";

const FIXTURE = new URL("./fixtures/main-0-120.json.gz", import.meta.url);
const whole = JSON.parse(gunzipSync(readFileSync(FIXTURE)).toString()) as { rows: unknown[] };

async function collect(rows: AsyncIterable<unknown>): Promise<unknown[]> {
  const out: unknown[] = [];
  for await (const row of rows) out.push(row);
  return out;
}

describe("readRows", () => {
  test("streams the rows of the runner's output one at a time, whatever the chunking", async () => {
    const rows = await collect(readRows(createReadStream(FIXTURE).pipe(createGunzip())));
    const committed = parseFingerprints(readFileSync(new URL("./fingerprint.txt", import.meta.url), "utf8")).get(120);
    expect(hashRows({ rows })).toBe(committed);
    expect(rows.length).toBe(whole.rows.length);
    expect(rows[0]).toEqual(whole.rows[0]);
    expect(rows.at(-1)).toEqual(whole.rows.at(-1));

    // 7-byte chunks split strings, numbers and arrays at every kind of boundary.
    const bytes = gunzipSync(readFileSync(FIXTURE));
    const tiny = Readable.from((function* () { for (let i = 0; i < bytes.length; i += 7) yield bytes.subarray(i, i + 7); })());
    expect(hashRows({ rows: await collect(readRows(tiny)) })).toBe(committed);
  });
});
