import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// Se publica con GitHub Pages desde /docs en la rama main.
export default defineConfig({
  base: "./",
  plugins: [react()],
  build: { outDir: "../docs", emptyOutDir: true },
  define: { global: "globalThis" },
});
