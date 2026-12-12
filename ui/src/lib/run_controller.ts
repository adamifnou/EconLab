import type { Summary } from "./series";

export type RunState = {
  status: "running" | "paused" | "stopped" | "done" | "failed";
  summaries: Summary[];
  error?: { tick: number; message: string };
};

export type WorkerLike = {
  onmessage: ((e: { data: any }) => void) | null;
  postMessage(message: unknown): void;
  terminate(): void;
};

const BATCH = 100; // shortcut: fixed batch size, make it adaptive to keep batches under 200 ms

export function createRunController(makeWorker: () => WorkerLike, onChange: (state: RunState) => void) {
  return {
    start(text: string, days: number) {
      const worker = makeWorker();
      const summaries: Summary[] = [];
      let remaining = days;
      const next = () => {
        const batch = Math.min(BATCH, remaining);
        remaining -= batch;
        worker.postMessage({ type: "step", days: batch });
      };
      worker.onmessage = (e) => {
        summaries.push(...e.data.summaries);
        if (remaining > 0) next();
        onChange({ status: remaining > 0 ? "running" : "done", summaries: [...summaries] });
      };
      worker.postMessage({ type: "start", text });
      next();
    },
  };
}
