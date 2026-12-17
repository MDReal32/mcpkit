export const readScopes = (record: Record<string, unknown>, path: string) => {
  const value = record.scopes;
  if (value === undefined) {
    return undefined;
  }
  if (!Array.isArray(value) || value.length === 0 || value.some((scope) => typeof scope !== "string" || scope.trim() === "")) {
    throw new Error(`${path}.scopes must be a non-empty list of non-empty strings`);
  }
  return value as string[];
};
