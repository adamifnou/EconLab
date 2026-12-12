import { describe, expect, it } from "vitest";
import { createRunController } from "./run_controller";

function fakeWorker() {
  const posted: any[] = [];
  const worker = {
    posted,
    onmessage: null as ((e: { data: any }) => void) | null,
    postMessage(m: any) {
      posted.push(m);
    },
    terminated: 0,
    terminate() {
      this.terminated++;
    },
  };
  return worker;
}

describe("run controller, basic run", () => {
  it("starts the worker, asks for one batch at a time until `days` ticks are run, then is done", () => {
    const worker = fakeWorker();
    const states: any[] = [];
    const controller = createRunController(
      () => worker,
      (s) => states.push(s),
    );

    controller.start("the manifest", 10);
    expect(worker.posted[0]).toEqual({ type: "start", text: "the manifest" });
    expect(worker.posted).toHaveLength(2);

    let tick = 0;
    let requested = 0;
    let replies = 0;
    while (worker.posted.length > 1 + replies && replies < 50) {
      const step = worker.posted[1 + replies];
      expect(step.type).toBe("step");
      expect(step.days).toBeGreaterThan(0);
      requested += step.days;
      expect(requested).toBeLessThanOrEqual(10);
      const summaries = Array.from({ length: step.days }, () => ({ tick: ++tick }));
      worker.onmessage!({ data: { summaries, tick, error: null } });
      replies++;
    }

    expect(requested).toBe(10);
    expect(worker.posted).toHaveLength(1 + replies);
    const last = states[states.length - 1];
    expect(last.status).toBe("done");
    expect(last.summaries.map((s: any) => s.tick)).toEqual([1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
    expect(states.length).toBeGreaterThanOrEqual(replies);
  });
});

describe("run controller, pause, resume and stop", () => {
  const setup = () => {
    const worker = fakeWorker();
    const states: any[] = [];
    const controller = createRunController(
      () => worker,
      (s) => states.push(s),
    );
    let tick = 0;
    const reply = (index: number) => {
      const step = worker.posted[index];
      const summaries = Array.from({ length: step.days }, () => ({ tick: ++tick }));
      worker.onmessage!({ data: { summaries, tick, error: null } });
      return step.days as number;
    };
    return { worker, states, controller, reply };
  };

  it("pause asks for no further batch but keeps the in-flight reply; resume asks for exactly one and finishes", () => {
    const { worker, states, controller, reply } = setup();
    controller.start("m", 1000);
    controller.pause();
    const first = reply(1);
    expect(worker.posted).toHaveLength(2);
    expect(states[states.length - 1].status).toBe("paused");
    expect(states[states.length - 1].summaries).toHaveLength(first);

    controller.resume();
    expect(worker.posted).toHaveLength(3);
    let replied = 2;
    let total = first;
    while (worker.posted.length > replied && replied < 5000) {
      total += reply(replied);
      replied++;
    }
    expect(total).toBe(1000);
    expect(states[states.length - 1].status).toBe("done");
  });

  it("stop terminates the worker, keeps the summaries so far, and ignores a late reply", () => {
    const { worker, states, controller, reply } = setup();
    controller.start("m", 1000);
    const first = reply(1);
    controller.stop();
    expect(worker.terminated).toBe(1);
    expect(states[states.length - 1].status).toBe("stopped");
    expect(states[states.length - 1].summaries).toHaveLength(first);

    const postedBefore = worker.posted.length;
    const statesBefore = states.length;
    reply(postedBefore - 1);
    expect(worker.posted).toHaveLength(postedBefore);
    expect(states).toHaveLength(statesBefore);
  });
});
