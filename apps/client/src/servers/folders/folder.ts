import type { Server } from "../server";

export interface Folder {
  name: string;
  path: string;
  folders: Folder[];
  servers: Server[];
}
