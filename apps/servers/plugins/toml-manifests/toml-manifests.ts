import type { Plugin, Rollup } from "vite";
import { stringify } from "smol-toml";

import { evaluateEntry } from "./evaluate-entry";
import { toManifest } from "./to-manifest";
import { validateDefinitions } from "./validate-definitions";

const isEntryChunk = (output: Rollup.OutputAsset | Rollup.OutputChunk): output is Rollup.OutputChunk =>
  output.type === "chunk" && output.isEntry;

export const tomlManifests = (): Plugin => ({
  name: "usemcpkit:toml-manifests",
  apply: "build",
  async generateBundle(_options, bundle) {
    const entries = Object.values(bundle).filter(isEntryChunk);
    if (entries.length !== 1) {
      this.error(`expected one entry, found ${entries.length}`);
    }
    const [entry] = entries;
    const definitions = validateDefinitions(await evaluateEntry(entry.code));
    delete bundle[entry.fileName];
    for (const definition of definitions) {
      this.emitFile({
        type: "asset",
        fileName: `${definition.name}.toml`,
        source: stringify(toManifest(definition))
      });
    }
  }
});
