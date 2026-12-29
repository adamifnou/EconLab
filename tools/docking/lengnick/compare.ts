// Lengnick comparison tooling (ticket 100; protocol docs/docking/lengnick-2013.md §7,
// amendment 2026-12-29 second). The runner's output is one JSON object whose "rows"
// array is too big to hold, so readRows streams it and yields one parsed row at a time.

// shortcut: each row must be an object or array, not a bare scalar; upgrade if the runner ever emits those.
export async function* readRows(stream: AsyncIterable<Buffer | string>): AsyncIterable<unknown> {
  const decoder = new TextDecoder();
  let depth = 0; // open { and [ outside strings
  let inString = false;
  let escaped = false;
  let key = ""; // the string being read directly inside the top-level object, closing quote included
  let lastKey = ""; // the last such string: the key of the value that follows
  let rowsDepth = 0; // depth inside the "rows" array, 0 while outside it
  let row = "";

  function* scan(text: string): Generator<unknown> {
    for (const c of text) {
      const inRow = rowsDepth > 0 && depth > rowsDepth;
      if (inString) {
        if (inRow) row += c;
        else if (depth === 1) key += c;
        if (escaped) escaped = false;
        else if (c === "\\") escaped = true;
        else if (c === '"') {
          inString = false;
          if (depth === 1) lastKey = key.slice(0, -1);
        }
        continue;
      }
      const open = c === "{" || c === "[";
      const close = c === "}" || c === "]";
      if (c === '"') {
        inString = true;
        key = "";
      }
      if (inRow || (open && depth === rowsDepth && rowsDepth > 0)) row += c;
      if (open && depth === 1 && c === "[" && lastKey === "rows") rowsDepth = 2;
      if (open) depth++;
      if (close) depth--;
      if (close && rowsDepth > 0) {
        if (depth === rowsDepth) {
          yield JSON.parse(row);
          row = "";
        } else if (depth < rowsDepth) rowsDepth = 0;
      }
    }
  }

  for await (const chunk of stream) {
    yield* scan(typeof chunk === "string" ? chunk : decoder.decode(chunk, { stream: true }));
  }
}
