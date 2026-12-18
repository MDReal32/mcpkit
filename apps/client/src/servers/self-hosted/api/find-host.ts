import { failureOf } from "../../api/failure-of";
import type { FoundHost } from "../found-host";
import { sitePath } from "./site-path";

export const findHost = async (server: string, product: string, host: string) => {
  const response = await fetch(`${sitePath(server)}/find`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ product, host })
  });
  if (!response.ok) {
    throw await failureOf(response);
  }
  const found: FoundHost = await response.json();
  return found;
};
