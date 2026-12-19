import init, { catalogue, check, describe, engine_version, tidy } from "../../crates/wasm/pkg/econlab_wasm.js";
import { readManifest } from "./lib/manifest_text";

await init();

// Parsed once; read with readManifest so whole-number defaults and limits stay exact.
export const modules: any[] = readManifest(catalogue()) as unknown as any[];

export { check, describe, engine_version, tidy };
