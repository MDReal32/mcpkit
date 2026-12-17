import type { Server } from "../server";

export const pickServer = (servers: Server[], name: string) => servers.find((server) => server.name === name) ?? servers[0];
