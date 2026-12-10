# Rust engine, TypeScript UI

EconLab targets hundreds of thousands of agents, and the user accepts slower development in exchange for simulation quality. The whole engine, kernel and economic modules, is therefore written in Rust. It runs natively and, compiled to WebAssembly, in the browser. The UI comes after the Phase 1 engine and is written in TypeScript (Node 26, npm).

## Considered Options

- **TypeScript everywhere:** one language and faster development. Chosen first, then dropped when the population target rose: moving to WebAssembly later would mean rewriting the engine.
- **Rust kernel, TypeScript modules:** every agent decision would cross the language boundary, which could cancel much of the speed gain.
- **Python:** large download and slow startup in a browser.

## Consequences

- A new economic module requires Rust. Scenarios, settings and rules remain data and do not.
- The kernel and the economic modules are separate Cargo packages. CI fails if the kernel package depends on a module package (SRS 3.2).
- The kernel stores numeric state in plain arrays, hidden behind its interface. A simplified JavaScript test with 300,000 agents on an Apple M2 took about 42 ms per tick this way, against about 590 ms with one object per agent.
- At this scale the full event history does not fit in memory, so older events must be saved to disk or dropped.
- A 300,000-agent benchmark runs as soon as the Phase 1 kernel works, before many modules depend on it.
- The engine starts with no third-party libraries. UI framework, charts, browser storage, home server and manifest-checking library are chosen by the ticket that first needs them.
