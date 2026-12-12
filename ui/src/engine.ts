import init, { check, engine_version, tidy } from "../../crates/wasm/pkg/econlab_wasm.js";

await init();

export { check, engine_version, tidy };
