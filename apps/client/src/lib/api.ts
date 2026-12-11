import type { Server } from "./server";

interface ConnectionStart {
  url: string;
}

const failureOf = async (response: Response) => new Error(await response.text());

export const fetchServers = async () => {
  const response = await fetch("/api/servers");
  if (!response.ok) {
    throw await failureOf(response);
  }
  const servers: Server[] = await response.json();
  return servers;
};

export const startConnection = async (name: string) => {
  const response = await fetch(`/api/servers/${encodeURIComponent(name)}/connect`, { method: "POST" });
  if (!response.ok) {
    throw await failureOf(response);
  }
  const start: ConnectionStart = await response.json();
  return start.url;
};
