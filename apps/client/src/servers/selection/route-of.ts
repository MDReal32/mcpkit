import type { Route } from "./route";

export const routeOf = (): Route => {
  const [server = "", site] = window.location.hash.slice(1).split("/").map(decodeURIComponent);
  return { server, site: site || null };
};
