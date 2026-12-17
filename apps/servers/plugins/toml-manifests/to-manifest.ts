import type { Auth, ServerDefinition } from "../../src/types";

const toManifestAuth = (auth: Auth) => {
  if (auth.type === "device_flow") {
    return { type: auth.type, client_id: auth.clientId };
  }
  return { ...auth };
};

export const toManifest = (definition: ServerDefinition) => {
  const { timeouts, auth, ...rest } = definition;
  const manifest = { ...rest, auth: toManifestAuth(auth) };
  if (timeouts === undefined) {
    return manifest;
  }
  return {
    ...manifest,
    timeouts: {
      ...(timeouts.signInSeconds === undefined ? {} : { sign_in_seconds: timeouts.signInSeconds }),
      ...(timeouts.requestSeconds === undefined ? {} : { request_seconds: timeouts.requestSeconds })
    }
  };
};
