export const assertKeys = (record: Record<string, unknown>, allowed: readonly string[], path: string) => {
  for (const key of Object.keys(record)) {
    if (!allowed.includes(key)) {
      throw new Error(`${path} has an unknown field "${key}"`);
    }
  }
};
