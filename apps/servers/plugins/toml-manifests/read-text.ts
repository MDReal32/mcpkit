export const readText = (record: Record<string, unknown>, key: string, path: string) => {
  const value = record[key];
  if (typeof value !== "string" || value.trim() === "") {
    throw new Error(`${path}.${key} must be a non-empty string`);
  }
  return value;
};
