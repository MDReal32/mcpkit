import { NEW_SITE_KEY } from "../self-hosted/const";
import type { Route } from "./route";

export const routeOf = (): Route => {
  const [path = "", query = ""] = window.location.hash.slice(1).split("?");
  const [server = "", site] = path.split("/").map(decodeURIComponent);
  const params = new URLSearchParams(query);
  const prefill = params.has(NEW_SITE_KEY)
    ? {
        session: params.get("session"),
        name: params.get("name") ?? "",
        product: params.get("product") ?? "",
        host: params.get("host") ?? ""
      }
    : null;
  return { server, site: site || null, prefill };
};
