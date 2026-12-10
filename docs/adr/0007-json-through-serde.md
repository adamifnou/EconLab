# Saved text is JSON, read and written with serde

Checkpoints are JSON, read and written with `serde` and `serde_json`. These are EconLab's first third-party libraries in the engine. Both are the standard choice in Rust, and both work in WebAssembly.

A hand-written JSON reader was rejected. It reads files that may be damaged, which makes it risky code to own, and it would do nothing for economics.

## Consequences

- The kernel depends on `serde` alone and only makes its types readable by it. `econlab-model` depends on `serde_json` and chooses the format, so the kernel never learns that it is JSON.
- `serde_json` keeps 64-bit whole numbers exact. Decimals need its `float_roundtrip` feature, which must stay on (ADR 0002).
- Renaming a field or variant of a saved type changes the format, and so needs a new format version.
- By default `serde` ignores unknown fields and reads a missing optional field as none. Saved types must refuse both.
