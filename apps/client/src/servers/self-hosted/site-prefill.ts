/**
 * What the add form starts with when the page is opened for it (`#gitlab?new&session=…&name=…&product=…&host=…`); the
 * session is the waiting `codemode.addSite` call's.
 */
export interface SitePrefill {
  session: string | null;
  name: string;
  product: string;
  host: string;
}
