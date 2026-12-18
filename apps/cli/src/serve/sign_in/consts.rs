/// How long a tool call waits for the user to finish a sign-in, in seconds, unless the definition of the server says
/// otherwise.
pub const CONNECT_WAIT_SECONDS: u64 = 180;

/// How often a waiting tool call looks for the saved token, in milliseconds.
pub const CONNECT_POLL_MILLISECONDS: u64 = 1000;
