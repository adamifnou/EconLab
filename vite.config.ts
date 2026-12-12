import { fileURLToPath } from "node:url";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

const repoRoot = fileURLToPath(new URL(".", import.meta.url));

export default defineConfig({
  root: "ui",
  base: "./",
  plugins: [svelte()],
  worker: { format: "es" },
  build: {
    outDir: "dist",
    emptyOutDir: true,
  },
  server: {
    fs: { allow: [repoRoot] },
  },
  preview: {
    port: 4173,
    strictPort: true,
  },
  test: {
    root: "ui",
    include: ["src/**/*.test.ts"],
    environment: "node",
  },
});
