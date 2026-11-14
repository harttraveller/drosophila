import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

// The page is embedded in the Tauri window from `dist`, so every address in it
// is relative. `pnpm dev` serves it to a browser instead, where it talks to the
// backend's `serve` binary over HTTP.
export default defineConfig({
  plugins: [react()],
  base: "./",
  server: { port: 5173, strictPort: true, host: "127.0.0.1" },
  build: { target: "es2022", chunkSizeWarningLimit: 1500 },
});
