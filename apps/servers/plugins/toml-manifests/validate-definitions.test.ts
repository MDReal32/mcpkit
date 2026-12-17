import { describe, expect, it } from "vitest";

import { validateDefinitions } from "./validate-definitions";

const valid = () => ({
  name: "cloudflare",
  title: "Cloudflare",
  section: "cloud",
  connect: { type: "remote", url: "https://mcp.cloudflare.com/mcp" },
  auth: { type: "dcr" }
});

describe("validateDefinitions", () => {
  it("accepts a valid definition", () => {
    expect(validateDefinitions([valid()])).toEqual([valid()]);
  });

  it("refuses something that is not an array", () => {
    expect(() => validateDefinitions(valid())).toThrow("SERVERS must be an array");
  });

  it("refuses a name used twice", () => {
    expect(() => validateDefinitions([valid(), valid()])).toThrow("is used twice");
  });

  it("refuses an unknown field", () => {
    expect(() => validateDefinitions([{ ...valid(), extra: 1 }])).toThrow('unknown field "extra"');
  });

  it("refuses a name that is not a file name", () => {
    expect(() => validateDefinitions([{ ...valid(), name: "Cloud Flare" }])).toThrow("must be lowercase");
  });

  it("refuses an empty title", () => {
    expect(() => validateDefinitions([{ ...valid(), title: " " }])).toThrow("title must be a non-empty string");
  });

  it("refuses a connect or auth type that is not supported", () => {
    expect(() => validateDefinitions([{ ...valid(), connect: { type: "repo", url: "https://x.y" } }])).toThrow(
      "connect.type"
    );
    expect(() => validateDefinitions([{ ...valid(), auth: { type: "token" } }])).toThrow("auth.type");
  });

  it("accepts a device flow auth with a client id and refuses one without", () => {
    const auth = {
      type: "device_flow",
      clientId: "abc",
      deviceAuthorizationEndpoint: "https://example.org/device",
      tokenEndpoint: "https://example.org/token",
      scopes: ["read:user"]
    };
    expect(validateDefinitions([{ ...valid(), auth }])[0]?.auth).toEqual(auth);
    expect(() => validateDefinitions([{ ...valid(), auth: { ...auth, clientId: undefined } }])).toThrow("auth.clientId");
    expect(() => validateDefinitions([{ ...valid(), auth: { ...auth, tokenEndpoint: "nope" } }])).toThrow("not a url");
    expect(() => validateDefinitions([{ ...valid(), auth: { ...auth, scopes: [] } }])).toThrow("auth.scopes");
    expect(() => validateDefinitions([{ ...valid(), auth: { type: "dcr", clientId: "abc" } }])).toThrow();
  });

  it("refuses a url that is not a url", () => {
    expect(() => validateDefinitions([{ ...valid(), connect: { type: "remote", url: "nope" } }])).toThrow("not a url");
  });

  it("accepts timeouts and returns them", () => {
    const timeouts = { signInSeconds: 300, requestSeconds: 90 };
    expect(validateDefinitions([{ ...valid(), timeouts }])[0]?.timeouts).toEqual(timeouts);
  });

  it("refuses a timeout that is zero, fractional or not a number", () => {
    for (const value of [0, 1.5, "30", -1]) {
      expect(() => validateDefinitions([{ ...valid(), timeouts: { requestSeconds: value } }])).toThrow(
        "whole number of seconds"
      );
    }
  });

  it("refuses an unknown timeout", () => {
    expect(() => validateDefinitions([{ ...valid(), timeouts: { forever: 1 } }])).toThrow('unknown field "forever"');
  });

  it("accepts a permissions link", () => {
    const permissions = { type: "url", url: "https://dash.example.org/tokens" };
    expect(validateDefinitions([{ ...valid(), permissions }])[0]?.permissions).toEqual(permissions);
  });

  it("refuses a permissions type that is not supported or a url that is not a url", () => {
    expect(() => validateDefinitions([{ ...valid(), permissions: { type: "modal" } }])).toThrow("permissions.type");
    expect(() => validateDefinitions([{ ...valid(), permissions: { type: "url", url: "nope" } }])).toThrow(
      "not a url"
    );
  });
});
