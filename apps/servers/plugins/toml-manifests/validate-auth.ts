import type { Auth } from "../../src/types";
import { assertKeys } from "./assert-keys";
import { assertRecord } from "./assert-record";
import { readScopes } from "./read-scopes";
import { readText } from "./read-text";
import { readUrl } from "./read-url";

export const validateAuth = (value: unknown, path: string): Auth => {
  const record = assertRecord(value, path);
  const type = readText(record, "type", path);
  if (type === "dcr") {
    assertKeys(record, ["type"], path);
    return { type };
  }
  if (type === "device_flow") {
    assertKeys(record, ["type", "clientId", "deviceAuthorizationEndpoint", "tokenEndpoint", "scopes"], path);
    const scopes = readScopes(record, path);
    return {
      type,
      clientId: readText(record, "clientId", path),
      deviceAuthorizationEndpoint: readUrl(record, "deviceAuthorizationEndpoint", path),
      tokenEndpoint: readUrl(record, "tokenEndpoint", path),
      ...(scopes === undefined ? {} : { scopes })
    };
  }
  throw new Error(`${path}.type "${type}" is not supported`);
};
