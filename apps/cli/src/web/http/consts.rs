pub const INDEX_HTML: &str = include_str!("../../../../client/build/index.html");

pub const HTML_TYPE: &str = "text/html; charset=utf-8";

pub const JSON_TYPE: &str = "application/json";

/// The largest request body read: the forms of the page are far smaller.
pub const BODY_LIMIT_BYTES: u64 = 64 * 1024;

pub const TEXT_TYPE: &str = "text/plain; charset=utf-8";
