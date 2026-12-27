import { defineConfig } from "vite";

// The page draws with the app's own logo code, so the dev server may read one folder up.
export default defineConfig({
  root: import.meta.dirname,
  base: "./",
  server: { port: 5270, fs: { allow: [".."] } },
  build: { outDir: "dist", target: "es2022" },
});
