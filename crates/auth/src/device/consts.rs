/// The grant type that trades a device code for a token (RFC 8628).
pub const DEVICE_GRANT_TYPE: &str = "urn:ietf:params:oauth:grant-type:device_code";

/// Seconds between two polls when the server names no interval (RFC 8628, section 3.2).
pub const DEFAULT_POLL_INTERVAL_SECONDS: u64 = 5;

/// Seconds added to the interval each time the server answers `slow_down`.
pub const SLOW_DOWN_SECONDS: u64 = 5;
