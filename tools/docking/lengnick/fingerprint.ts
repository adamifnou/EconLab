// Fingerprints main/0 of the Lengnick (2013) docking: SHA-256 over the recorded rows of one seed.
// Run: node tools/docking/lengnick/fingerprint.ts <months> [--update]

import { createHash } from "node:crypto";
import { execFileSync, spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const DAYS_PER_MONTH = 21; // protocol 2.3

/** The experiment cut to its first seed and `months` months; the input is not changed. */
export function experimentFor<T extends { days: number; seeds: unknown[] }>(file: T, months: number): T {
  if (!Number.isInteger(months) || months < 1) throw new Error(`months must be a whole number of at least 1, not ${months}`);
  return { ...file, days: months * DAYS_PER_MONTH, seeds: [file.seeds[0]] };
}

/** SHA-256 hex of the output's rows only, so the platform named in the metadata cannot change it. */
export function hashRows(output: { rows: unknown[] }): string {
  return createHash("sha256").update(JSON.stringify(output.rows)).digest("hex");
}

/** One `<months> <sha256>` entry per line; blank lines are ignored. */
export function parseFingerprints(text: string): Map<number, string> {
  const entries = new Map<number, string>();
  for (const line of text.split("\n")) {
    const [months, hash] = line.trim().split(/\s+/);
    if (months) entries.set(Number(months), hash);
  }
  return entries;
}

export function checkFingerprint(months: number, hash: string, committed: string): { pass: boolean; message: string } {
  const expected = parseFingerprints(committed).get(months);
  if (expected === undefined) return { pass: false, message: `no entry for ${months} months in fingerprint.txt (actual ${hash})` };
  if (expected !== hash) return { pass: false, message: `mismatch at ${months} months: expected ${expected}, actual ${hash}` };
  return { pass: true, message: `${months} months match ${hash}` };
}

const ROOT = fileURLToPath(new URL("../../../", import.meta.url));
const DOCS = `${ROOT}docs/docking/lengnick-2013/`;
const FINGERPRINT = `${ROOT}tools/docking/lengnick/fingerprint.txt`;
const BINARY = `${ROOT}target/release/econlab-experiment`;

/** Runs main/0 for `months` months in a temp dir whose layout lets the file's `../../ic1.json` resolve. */
function run(months: number): { rows: unknown[] } {
  // Seeds are 64-bit, beyond a JS number: marked as text while parsed, then written back as digits.
  const text = readFileSync(`${DOCS}experiments/main/0.json`, "utf8").replace(/^(\s+)(\d{16,})(,?)$/gm, '$1"@@$2@@"$3');
  const cut = JSON.stringify(experimentFor(JSON.parse(text), months), null, 2).replace(/"@@(\d+)@@"/g, "$1");
  const dir = mkdtempSync(join(tmpdir(), "lengnick-fingerprint-"));
  try {
    mkdirSync(join(dir, "experiments", "main"), { recursive: true });
    copyFileSync(`${DOCS}ic1.json`, join(dir, "ic1.json"));
    writeFileSync(join(dir, "experiments", "main", "0.json"), cut);
    execFileSync("cargo", ["build", "--release", "--locked", "-p", "econlab-experiment"], { cwd: ROOT, stdio: "inherit" });
    const r = spawnSync(BINARY, [join(dir, "experiments", "main", "0.json")], { maxBuffer: 2 ** 31 - 1 });
    if (r.status !== 0) throw new Error(`main/0 failed: ${r.error?.message ?? ""} signal ${r.signal} status ${r.status}: ${r.stderr}`);
    return JSON.parse(r.stdout.toString());
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const months = Number(process.argv[2]);
  const hash = hashRows(run(months));
  const committed = existsSync(FINGERPRINT) ? readFileSync(FINGERPRINT, "utf8") : "";
  if (process.argv.includes("--update")) {
    const entries = parseFingerprints(committed).set(months, hash);
    writeFileSync(FINGERPRINT, [...entries].sort((a, b) => a[0] - b[0]).map(([m, h]) => `${m} ${h}`).join("\n") + "\n");
    console.log(`${months} months: ${hash} written`);
  } else {
    const { pass, message } = checkFingerprint(months, hash, committed);
    console.log(message);
    process.exit(pass ? 0 : 1);
  }
}
