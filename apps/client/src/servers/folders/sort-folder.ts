import type { Folder } from "./folder";

export const sortFolder = (folder: Folder): Folder => ({
  ...folder,
  folders: folder.folders.map(sortFolder).sort((first, second) => first.name.localeCompare(second.name)),
  servers: [...folder.servers].sort((first, second) => first.title.localeCompare(second.title))
});
