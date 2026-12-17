import { readText } from "./read-text";

export const readUrl = (record: Record<string, unknown>, key: string, path: string) => {
  const value = readText(record, key, path);
  if (!URL.canParse(value)) {
    throw new Error(`${path}.${key} is not a url`);
  }
  return value;
};
