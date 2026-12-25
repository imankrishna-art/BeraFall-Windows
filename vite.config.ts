import { defineConfig } from "vite";
import { resolve } from "node:path";

export default defineConfig({
  base: "./",
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: {
      ignored: ["**/src-tauri/**"]
    }
  },
  build: {
    outDir: "dist",
    emptyOutDir: true,
    target: "es2022",
    rollupOptions: {
      input: {
        splash: resolve(__dirname, "splash.html"),
        overlay: resolve(__dirname, "overlay.html"),
        pill: resolve(__dirname, "pill.html"),
        settings: resolve(__dirname, "settings.html")
      }
    }
  }
});
