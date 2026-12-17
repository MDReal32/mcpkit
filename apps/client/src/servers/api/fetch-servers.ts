import type { Server } from "../server";
import { failureOf } from "./failure-of";

export const fetchServers = async () => {
  const response = await fetch("/api/servers");
  if (!response.ok) {
    throw await failureOf(response);
  }
  const servers: Server[] = await response.json();
  return servers;
};
