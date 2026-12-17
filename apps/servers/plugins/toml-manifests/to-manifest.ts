import type { Auth, ServerDefinition, Timeouts } from "../../src/types";

const toManifestAuth = (auth: Auth) => {
  if (auth.type === "device_flow") {
    return {
      type: auth.type,
      client_id: auth.clientId,
      device_authorization_endpoint: auth.deviceAuthorizationEndpoint,
      token_endpoint: auth.tokenEndpoint,
      ...(auth.scopes === undefined ? {} : { scopes: auth.scopes })
    };
  }
  return { ...auth };
};

const toManifestTimeouts = (timeouts: Timeouts) => ({
  ...(timeouts.signInSeconds === undefined ? {} : { sign_in_seconds: timeouts.signInSeconds }),
  ...(timeouts.requestSeconds === undefined ? {} : { request_seconds: timeouts.requestSeconds })
});

export const toManifest = (definition: ServerDefinition) => {
  const { name, title, section, connect, auth, permissions, timeouts } = definition;
  return {
    name,
    title,
    section,
    connect,
    auth: toManifestAuth(auth),
    ...(permissions === undefined ? {} : { permissions }),
    ...(timeouts === undefined ? {} : { timeouts: toManifestTimeouts(timeouts) })
  };
};
