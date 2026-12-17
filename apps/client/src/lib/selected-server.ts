import type { Server } from "./server";

export const hashOf = () => decodeURIComponent(window.location.hash.slice(1));

export const selectServer = (name: string) => {
  window.location.hash = encodeURIComponent(name);
};

export const pickServer = (servers: Server[], name: string) => servers.find((server) => server.name === name) ?? servers[0];
