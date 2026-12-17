import type { ServerDefinition } from "../../src/types";
import { assertKeys } from "./assert-keys";
import { assertRecord } from "./assert-record";
import { SERVER_NAME_PATTERN } from "./consts";
import { readText } from "./read-text";
import { validateAuth } from "./validate-auth";
import { validateConnect } from "./validate-connect";
import { validatePermissions } from "./validate-permissions";
import { validateTimeouts } from "./validate-timeouts";

export const validateDefinition = (value: unknown, path: string): ServerDefinition => {
  const record = assertRecord(value, path);
  assertKeys(record, ["name", "title", "section", "connect", "auth", "permissions", "timeouts"], path);
  const name = readText(record, "name", path);
  if (!SERVER_NAME_PATTERN.test(name)) {
    throw new Error(`${path}.name "${name}" must be lowercase letters, digits and dashes, starting with a letter`);
  }
  return {
    name,
    title: readText(record, "title", path),
    section: readText(record, "section", path),
    connect: validateConnect(record.connect, `${path}.connect`),
    auth: validateAuth(record.auth, `${path}.auth`),
    ...(record.permissions === undefined
      ? {}
      : { permissions: validatePermissions(record.permissions, `${path}.permissions`) }),
    ...(record.timeouts === undefined ? {} : { timeouts: validateTimeouts(record.timeouts, `${path}.timeouts`) })
  };
};
