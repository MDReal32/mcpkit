import { ENTRY_EXPORT } from "./consts";

export const evaluateEntry = async (code: string) => {
  const module: Record<string, unknown> = await import(`data:text/javascript;base64,${Buffer.from(code).toString("base64")}`);
  return module[ENTRY_EXPORT];
};
