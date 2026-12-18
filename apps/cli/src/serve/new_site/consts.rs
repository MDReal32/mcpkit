/// How often a waiting `codemode.addSite` asks how its add form stands, in milliseconds.
pub const ADD_SITE_POLL_MILLISECONDS: u64 = 1000;

/// The query key that opens the add form of a server's page (`#gitlab?new&host=…`).
pub const NEW_SITE_KEY: &str = "new";
