export const readSeconds = (record: Record<string, unknown>, key: string, path: string) => {
  const value = record[key];
  if (value === undefined) {
    return undefined;
  }
  if (typeof value !== "number" || !Number.isSafeInteger(value) || value <= 0) {
    throw new Error(`${path}.${key} must be a whole number of seconds, more than zero`);
  }
  return value;
};
