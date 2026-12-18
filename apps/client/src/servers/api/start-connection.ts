import type { ConnectionStart } from "./connection-start";
import { failureOf } from "./failure-of";

export const startConnection = async (name: string) => {
  const response = await fetch(`/api/servers/${encodeURIComponent(name)}/connect`, { method: "POST" });
  if (!response.ok) {
    throw await failureOf(response);
  }
  const start: ConnectionStart = await response.json();
  return start.url;
};
