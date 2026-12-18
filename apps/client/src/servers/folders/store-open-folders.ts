import { OPEN_FOLDERS_KEY } from "./const";

export const storeOpenFolders = (paths: ReadonlySet<string>) => {
  localStorage.setItem(OPEN_FOLDERS_KEY, JSON.stringify([...paths]));
};
