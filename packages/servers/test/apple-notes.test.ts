import { validateManifest } from "@usemcpkit/native";
import { describe, expect, it } from "vitest";
import { notes } from "../src/servers/orgs";

describe("orgs/apple:notes", () => {
  it("compiles to a valid manifest", () => {
    expect(validateManifest(JSON.parse(JSON.stringify(notes)))).toEqual([]);
  });

  it("runs the committed bundle of a pinned commit, with no setup and no credentials", () => {
    const upstream = notes.upstream?.type === "stdio" ? notes.upstream : undefined;

    expect(notes.category).toBe("orgs/apple");
    expect(upstream).toMatchObject({ command: "node", args: ["{repo}/build/index.js"] });
    expect(upstream?.repo?.ref).toMatch(/^[0-9a-f]{40}$/);
    expect(upstream?.repo?.setup).toBeUndefined();
    expect(upstream?.forwardEnv).toBeUndefined();
    expect(notes.auth).toBeUndefined();
  });
});
