/** The fixed tab of the service itself, next to the self-hosted sites. */
export const CLOUD_TAB = "cloud";

/** The tab of the add form while it is open. */
export const NEW_TAB = "new";

/** How long the host field stays unchanged before the host is looked up. */
export const FIND_DELAY_MS = 1000;

/** How often an add form opened for a waiting call tells it that it is still open. */
export const PING_INTERVAL_MS = 60_000;

/** The hash query key that opens the add form, prefilled (`#gitlab?new&host=…`). */
export const NEW_SITE_KEY = "new";
