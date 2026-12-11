import { defineConfig } from "vite";

import { tomlManifests } from "./plugins/toml-manifests";

export default defineConfig({
  plugins: [tomlManifests()],
  build: {
    ssr: "src/main.ts",
    outDir: "build",
    emptyOutDir: true,
    minify: false
  }
});
