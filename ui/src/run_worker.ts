import init, { Run } from "../../crates/wasm/pkg/econlab_wasm.js";

let run: Run | undefined;
// Messages may arrive before init finishes: handling is chained behind it.
let ready = init();

self.onmessage = (e: MessageEvent) => {
  ready = ready.then(() => {
    const m = e.data;
    if (m.type === "start") {
      try {
        run = new Run(m.text);
      } catch (err) {
        self.postMessage({
          summaries: [],
          tick: 0,
          error: err instanceof Error ? err.message : String(err),
        });
      }
    } else if (m.type === "step" && run) {
      const t0 = performance.now();
      const json = run.step(m.days);
      const ms = performance.now() - t0;
      self.postMessage({
        summaries: JSON.parse(json),
        tick: run.tick(),
        error: run.error() ?? null,
        ms,
      });
    }
  }) as typeof ready;
};
