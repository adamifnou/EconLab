# The UI is Svelte 5 with TypeScript, built by Vite

The scenario editor is a TypeScript page in `ui/`. It uses Svelte 5 and is built by Vite. Vitest runs the unit tests and `svelte-check` checks the types.

Plain TypeScript was rejected. Forms are everywhere in the editor, and without a component framework every change would mean hand-written DOM updates. React was rejected as well. It has a larger runtime and more ceremony for the same work.

The page loads the wasm engine from `crates/wasm/pkg`, which `wasm-pack` builds.

## Consequences

- Svelte is the only runtime dependency. Vite, the Svelte plugin, TypeScript, `svelte-check` and Vitest are dev dependencies only.
- `npm run check` runs `svelte-check` and Vitest before the browser test, which runs against the built page.
- The page imports the engine's generated package and the example manifests. It does not hold its own copy of either.
- Svelte's component format and Vite's build settings become part of the UI's maintenance cost.
