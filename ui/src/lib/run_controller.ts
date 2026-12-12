import type { Summary } from "./series";

export type RunState = {
  status: "running" | "paused" | "stopped" | "done" | "failed";
  summaries: Summary[];
  error?: { tick: number; message: string };
};

export type WorkerLike = {
  onmessage: ((e: any) => void) | null; // any: a real Worker passes a MessageEvent, tests pass {data}
  postMessage(message: unknown): void;
  terminate(): void;
};

const FIRST_BATCH = 10;
const TARGET_MS = 100; // aim well under the 200 ms update limit

export function createRunController(
  makeWorker: () => WorkerLike,
  onChange: (state: RunState) => void,
  _now?: () => number, // unused: batches are sized from the reply's `ms`; the tests still pass a clock
) {
  let worker: WorkerLike | undefined;
  const summaries: Summary[] = [];
  let remaining = 0;
  let inFlight = false;
  let paused = false;
  let stopped = false;
  let size = FIRST_BATCH;
  let sent = 0;
  const emit = (status: RunState["status"]) => onChange({ status, summaries }); // the same array, grown in place; receivers must not rely on its identity changing
  const next = () => {
    const batch = Math.min(size, remaining);
    sent = batch;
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
        if (e.data.error) {
          stopped = true;
          worker!.terminate();
          onChange({
            status: "failed",
            summaries,
            error: { tick: e.data.tick, message: e.data.error },
          });
          return;
        }
        size = Math.min(
          Math.max(
            Math.round((sent * TARGET_MS) / Math.max(e.data.ms ?? 1, 1)),
            1,
          ),
          sent * 2,
        );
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
