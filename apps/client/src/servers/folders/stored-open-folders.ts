import { OPEN_FOLDERS_KEY } from "./const";

/** The folder paths the user left open, or null when nothing usable is stored; a broken value is removed. */
export const storedOpenFolders = (): ReadonlySet<string> | null => {
  const stored = localStorage.getItem(OPEN_FOLDERS_KEY);
  if (stored === null) {
    return null;
  }
  try {
    const paths: unknown = JSON.parse(stored);
    if (Array.isArray(paths) && paths.every((path) => typeof path === "string")) {
      return new Set(paths);
    }
  } catch (error) {
    if (!(error instanceof SyntaxError)) {
      throw error;
    }
  }
  localStorage.removeItem(OPEN_FOLDERS_KEY);
  return null;
};
