import { readFile } from "node:fs/promises";

const origin = "http://localhost";
const pkgDir = new URL("../../crates/wasm/pkg/", import.meta.url);
const types = { "econlab_wasm.js": "text/javascript", "econlab_wasm_bg.wasm": "application/wasm" };

/** Serves the wasm package to the page and opens it. */
export async function openEngine(page) {
  await page.route(`${origin}/**`, async (route) => {
    const { pathname } = new URL(route.request().url());
    if (pathname === "/") {
      return route.fulfill({ contentType: "text/html", body: "<!doctype html><html></html>" });
    }
    const name = pathname.replace(/^\/pkg\//, "");
    if (pathname.startsWith("/pkg/") && types[name]) {
      return route.fulfill({
        contentType: types[name],
        body: await readFile(new URL(name, pkgDir)),
      });
    }
    return route.fulfill({ status: 404, body: "not found" });
  });
  await page.goto(`${origin}/`);
}

/** Calls the package's export `name` with `args` and returns what it gives back. */
export function callEngine(page, name, ...args) {
  return page.evaluate(
    async ([name, args]) => {
      const mod = await import("/pkg/econlab_wasm.js");
      await mod.default();
      return mod[name](...args);
    },
    [name, args],
  );
}
