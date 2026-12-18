import type { Server } from "../server";
import type { Folder } from "./folder";
import { sectionPaths } from "./section-paths";
import { sortFolder } from "./sort-folder";

/** The folder tree of the servers' sections, each folder sorted by name and its servers by title. */
export const buildFolders = (servers: Server[]) => {
  const root: Folder = {
    name: "",
    path: "",
    folders: [],
    servers: []
  };
  for (const server of servers) {
    let folder = root;
    for (const path of sectionPaths(server.section)) {
      let child = folder.folders.find((candidate) => candidate.path === path);
      if (!child) {
        child = {
          name: path.slice(path.lastIndexOf("/") + 1),
          path,
          folders: [],
          servers: []
        };
        folder.folders.push(child);
      }
      folder = child;
    }
    folder.servers.push(server);
  }
  return sortFolder(root).folders;
};
