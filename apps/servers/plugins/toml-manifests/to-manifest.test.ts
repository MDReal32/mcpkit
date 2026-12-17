import { stringify } from "smol-toml";
import { describe, expect, it } from "vitest";

import { toManifest } from "./to-manifest";

const definition = {
  name: "cloudflare",
  title: "Cloudflare",
  section: "cloud",
  connect: { type: "remote", url: "https://mcp.cloudflare.com/mcp" },
  auth: { type: "dcr" }
} as const;

describe("toManifest", () => {
  it("writes no timeouts when the definition has none", () => {
    expect(stringify(toManifest(definition))).not.toContain("timeouts");
  });

  it("writes the device flow client id in snake_case", () => {
    const toml = stringify(toManifest({ ...definition, auth: { type: "device_flow", clientId: "abc" } }));
    expect(toml).toContain('type = "device_flow"');
    expect(toml).toContain('client_id = "abc"');
  });

  it("writes the timeouts in snake_case", () => {
    const toml = stringify(toManifest({ ...definition, timeouts: { signInSeconds: 300, requestSeconds: 90 } }));
    expect(toml).toContain("[timeouts]");
    expect(toml).toContain("sign_in_seconds = 300");
    expect(toml).toContain("request_seconds = 90");
  });

  it("writes only the timeouts that are set", () => {
    const toml = stringify(toManifest({ ...definition, timeouts: { requestSeconds: 90 } }));
    expect(toml).not.toContain("sign_in_seconds");
  });
});
