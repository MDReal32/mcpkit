import type { ServerDefinition } from "../../src/types";

export const toManifest = (definition: ServerDefinition) => {
  const { timeouts, ...rest } = definition;
  if (timeouts === undefined) {
    return { ...rest };
  }
  return {
    ...rest,
    timeouts: {
      ...(timeouts.signInSeconds === undefined ? {} : { sign_in_seconds: timeouts.signInSeconds }),
      ...(timeouts.requestSeconds === undefined ? {} : { request_seconds: timeouts.requestSeconds })
    }
  };
};
