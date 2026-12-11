import type { Timeouts } from "../../src/types";
import { assertKeys } from "./assert-keys";
import { assertRecord } from "./assert-record";
import { readSeconds } from "./read-seconds";

export const validateTimeouts = (value: unknown, path: string): Timeouts => {
  const record = assertRecord(value, path);
  assertKeys(record, ["signInSeconds", "requestSeconds"], path);
  const signInSeconds = readSeconds(record, "signInSeconds", path);
  const requestSeconds = readSeconds(record, "requestSeconds", path);
  return {
    ...(signInSeconds === undefined ? {} : { signInSeconds }),
    ...(requestSeconds === undefined ? {} : { requestSeconds })
  };
};
