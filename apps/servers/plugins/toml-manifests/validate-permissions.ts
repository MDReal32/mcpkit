import type { Permissions } from "../../src/types";
import { assertKeys } from "./assert-keys";
import { assertRecord } from "./assert-record";
import { readText } from "./read-text";

export const validatePermissions = (value: unknown, path: string): Permissions => {
  const record = assertRecord(value, path);
  const type = readText(record, "type", path);
  if (type !== "url") {
    throw new Error(`${path}.type "${type}" is not supported`);
  }
  assertKeys(record, ["type", "url"], path);
  const url = readText(record, "url", path);
  if (!URL.canParse(url)) {
    throw new Error(`${path}.url is not a url`);
  }
  return { type, url };
};
