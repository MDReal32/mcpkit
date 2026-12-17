import { failureOf } from "../../api/failure-of";
import { sitePath } from "./site-path";

export const replaceToken = async (server: string, site: string, product: string, token: string) => {
  const path = `${sitePath(server)}/${encodeURIComponent(site)}/${encodeURIComponent(product)}/token`;
  const response = await fetch(path, {
    method: "PUT",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ token })
  });
  if (!response.ok) {
    throw await failureOf(response);
  }
};
