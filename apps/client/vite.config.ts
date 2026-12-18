import tailwindcss from "@tailwindcss/vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";
import { viteSingleFile } from "vite-plugin-singlefile";

export const WEB_APP_ORIGIN = "http://127.0.0.1:4780";

export default defineConfig({
  plugins: [tailwindcss(), svelte(), viteSingleFile()],
  build: {
    outDir: "build",
    emptyOutDir: true
  },
  server: {
    host: "127.0.0.1",
    port: 4782,
    strictPort: true,
    proxy: {
      "/api": WEB_APP_ORIGIN
    }
  }
});
