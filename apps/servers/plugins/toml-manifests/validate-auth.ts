import type { Auth } from "../../src/types";
import { assertKeys } from "./assert-keys";
import { assertRecord } from "./assert-record";
import { readText } from "./read-text";

export const validateAuth = (value: unknown, path: string): Auth => {
  const record = assertRecord(value, path);
  const type = readText(record, "type", path);
  if (type === "dcr") {
    assertKeys(record, ["type"], path);
    return { type };
  }
  if (type === "device_flow") {
    assertKeys(record, ["type", "clientId"], path);
    return { type, clientId: readText(record, "clientId", path) };
  }
  throw new Error(`${path}.type "${type}" is not supported`);
};
