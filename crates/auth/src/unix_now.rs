use std::time::{SystemTime, UNIX_EPOCH};

/// The current time in seconds since the unix epoch.
pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the system clock is set before 1970")
        .as_secs()
}
