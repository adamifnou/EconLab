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
  let worker: WorkerLike | undefined;
  const summaries: Summary[] = [];
  let remaining = 0;
  let inFlight = false;
  let paused = false;
  let stopped = false;
  const emit = (status: RunState["status"]) => onChange({ status, summaries: [...summaries] });
  const next = () => {
    const batch = Math.min(BATCH, remaining);
    remaining -= batch;
    inFlight = true;
    worker!.postMessage({ type: "step", days: batch });
  };
  return {
    start(text: string, days: number) {
      worker = makeWorker();
      remaining = days;
      worker.onmessage = (e) => {
        if (stopped) return;
        inFlight = false;
        summaries.push(...e.data.summaries);
        if (remaining > 0 && !paused) next();
        emit(remaining === 0 ? "done" : paused ? "paused" : "running");
      };
      worker.postMessage({ type: "start", text });
      next();
    },
    pause() {
      paused = true;
    },
    resume() {
      paused = false;
      if (!inFlight && remaining > 0) next(); // an in-flight reply will ask for the next batch itself
      emit("running");
    },
    stop() {
      stopped = true;
      worker?.terminate();
      emit("stopped");
    },
  };
}
