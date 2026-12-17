import { stringify } from "smol-toml";
import { describe, expect, it } from "vitest";

import type { Auth } from "../../src/types";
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
    const auth: Auth = {
      type: "device_flow",
      clientId: "abc",
      deviceAuthorizationEndpoint: "https://example.org/device",
      tokenEndpoint: "https://example.org/token",
      scopes: ["read:user"]
    };
    const toml = stringify(toManifest({ ...definition, auth }));
    expect(toml).toContain('type = "device_flow"');
    expect(toml).toContain('client_id = "abc"');
    expect(toml).toContain('device_authorization_endpoint = "https://example.org/device"');
    expect(toml).toContain('token_endpoint = "https://example.org/token"');
    expect(toml).toContain('scopes = [ "read:user" ]');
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
