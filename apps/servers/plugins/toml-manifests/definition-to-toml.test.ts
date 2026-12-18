import { definitionToToml, type ServerDefinition } from "@usemcpkit/bindings";
import { describe, expect, it } from "vitest";

const definition: ServerDefinition = {
  name: "github",
  title: "GitHub",
  section: "git",
  connect: { type: "remote", url: "https://api.githubcopilot.com/mcp/" },
  auth: {
    type: "device_flow",
    clientId: "abc",
    deviceAuthorizationEndpoint: "https://example.org/device",
    tokenEndpoint: "https://example.org/token",
    scopes: ["read:user"]
  },
  timeouts: { signInSeconds: 300 }
};

describe("definitionToToml", () => {
  it("writes the field names of the TOML format in snake_case", () => {
    const toml = definitionToToml(definition);
    expect(toml).toContain('client_id = "abc"');
    expect(toml).toContain('device_authorization_endpoint = "https://example.org/device"');
    expect(toml).toContain("sign_in_seconds = 300");
  });

  it("refuses a definition that breaks a rule of the Rust core", () => {
    expect(() => definitionToToml({ ...definition, name: "Git Hub" })).toThrow("must be lowercase");
    expect(() => definitionToToml({ ...definition, timeouts: { requestSeconds: 0 } })).toThrow("more than zero");
  });
});
