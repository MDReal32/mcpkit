/** What the page shows, read from the URL hash: `#<server>` or `#<server>/<site>`. */
export interface Route {
  server: string;
  site: string | null;
}
