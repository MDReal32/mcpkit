import { failureOf } from "../../api/failure-of";
import { sitePath } from "./site-path";

export const removeSite = async (server: string, site: string) => {
  const response = await fetch(`${sitePath(server)}/${encodeURIComponent(site)}`, { method: "DELETE" });
  if (!response.ok) {
    throw await failureOf(response);
  }
};
