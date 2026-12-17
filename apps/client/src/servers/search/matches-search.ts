import type { Server } from "../server";

/** Whether a server's title holds the search text, ignoring case. */
export const matchesSearch = (server: Server, search: string) =>
  server.title.toLowerCase().includes(search.trim().toLowerCase());
