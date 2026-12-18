import { describe, expect, it } from "vitest";

import { readDefinitions } from "./read-definitions";

const definition = {
  name: "cloudflare",
  title: "Cloudflare",
  section: "cloud",
  connect: { type: "remote", url: "https://mcp.cloudflare.com/mcp" },
  auth: { type: "dcr" }
};

describe("readDefinitions", () => {
  it("returns the definitions of a list", () => {
    expect(readDefinitions([definition])).toEqual([definition]);
  });

  it("refuses something that is not a list", () => {
    expect(() => readDefinitions(definition)).toThrow("SERVERS must be an array");
  });

  it("refuses a name used twice", () => {
    expect(() => readDefinitions([definition, definition])).toThrow("is used twice");
  });
});
