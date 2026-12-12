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

describe("run controller, step error and batch sizing", () => {
  it("a step error fails the run, keeps its summaries, posts nothing more and terminates the worker", () => {
    const worker = fakeWorker();
    const states: any[] = [];
    const controller = createRunController(
      () => worker,
      (s) => states.push(s),
    );
    controller.start("m", 100);
    worker.onmessage!({
      data: { summaries: [{ tick: 6 }, { tick: 7 }], tick: 7, error: "some message" },
    });
    const last = states[states.length - 1];
    expect(last.status).toBe("failed");
    expect(last.error).toEqual({ tick: 7, message: "some message" });
    expect(last.summaries).toEqual([{ tick: 6 }, { tick: 7 }]);
    expect(worker.posted).toHaveLength(2);
    expect(worker.terminated).toBe(1);
  });

  it("starts with a small batch, grows it when replies are quick and shrinks it when they are slow", () => {
    const worker = fakeWorker();
    const controller = createRunController(
      () => worker,
      () => {},
    );
    controller.start("m", 1_000_000);
    let tick = 0;
    const reply = (index: number, ms: number) => {
      const days = worker.posted[index].days as number;
      const summaries = Array.from({ length: days }, () => ({ tick: ++tick }));
      worker.onmessage!({ data: { summaries, tick, error: null, ms } });
    };

    const first = worker.posted[1].days;
    expect(first).toBeGreaterThan(0);
    expect(first).toBeLessThanOrEqual(10);

    let index = 1;
    for (; index <= 6; index++) reply(index, 1);
    const grown = worker.posted[index].days;
    expect(grown).toBeGreaterThan(first);

    reply(index, 400);
    index++;
    const shrunk = worker.posted[index].days;
    expect(shrunk).toBeLessThan(grown);
    expect(shrunk).toBeGreaterThanOrEqual(1);

    for (let i = 0; i < 20; i++, index++) {
      reply(index, 400);
      expect(worker.posted[index + 1].days).toBeGreaterThanOrEqual(1);
    }
  });

  it("sizes batches from the worker's own step time, not the round trip", () => {
    const worker = fakeWorker();
    const controller = createRunController(
      () => worker,
      () => {},
    );
    controller.start("m", 1_000_000);
    let tick = 0;
    const reply = (index: number, ms: number) => {
      const days = worker.posted[index].days as number;
      const summaries = Array.from({ length: days }, () => ({ tick: ++tick }));
      worker.onmessage!({ data: { summaries, tick, error: null, ms } });
    };

    const first = worker.posted[1].days;
    let index = 1;
    for (; index <= 6; index++) reply(index, 1);
    const grown = worker.posted[index].days;
    expect(grown).toBeGreaterThan(first);

    reply(index, 400);
    index++;
    const shrunk = worker.posted[index].days;
    expect(shrunk).toBeLessThan(grown);
    expect(shrunk).toBeGreaterThanOrEqual(1);
  });

  it("resume after stop, done or failed posts nothing and never shows running again", () => {
    const ended = (how: "stop" | "done" | "failed") => {
      const worker = fakeWorker();
      const states: any[] = [];
      const controller = createRunController(
        () => worker,
        (s) => states.push(s),
      );
      controller.start("m", how === "done" ? 1 : 100);
      if (how === "stop") controller.stop();
      else {
        const error = how === "failed" ? "boom" : null;
        worker.onmessage!({ data: { summaries: [{ tick: 1 }], tick: 1, error, ms: 1 } });
      }
      const posted = worker.posted.length;
      const seen = states.length;
      controller.resume();
      expect(worker.posted).toHaveLength(posted);
      expect(states.slice(seen).filter((s) => s.status === "running")).toEqual([]);
      expect(states[states.length - 1].status).toBe({ stop: "stopped", done: "done", failed: "failed" }[how]);
    };
    ended("stop");
    ended("done");
    ended("failed");
  });
});
