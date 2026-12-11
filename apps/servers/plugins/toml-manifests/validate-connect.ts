import type { Connect } from "../../src/types";
import { assertKeys } from "./assert-keys";
import { assertRecord } from "./assert-record";
import { readText } from "./read-text";

export const validateConnect = (value: unknown, path: string): Connect => {
  const record = assertRecord(value, path);
  const type = readText(record, "type", path);
  if (type !== "remote") {
    throw new Error(`${path}.type "${type}" is not supported`);
  }
  assertKeys(record, ["type", "url"], path);
  const url = readText(record, "url", path);
  if (!URL.canParse(url)) {
    throw new Error(`${path}.url is not a url`);
  }
  return { type, url };
};
