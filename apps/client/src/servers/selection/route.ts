import type { SitePrefill } from "../self-hosted/site-prefill";

/** What the page shows, read from the URL hash: `#<server>`, `#<server>/<site>`, or `#<server>?new&…` for the add form. */
export interface Route {
  server: string;
  site: string | null;
  prefill: SitePrefill | null;
}
