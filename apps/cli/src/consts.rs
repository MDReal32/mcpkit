/// The address the permissions web app listens on. Local only.
pub const WEB_HOST: &str = "127.0.0.1";

/// The default port of the permissions web app.
pub const DEFAULT_WEB_PORT: u16 = 4780;

/// The path the authorization server redirects back to. The state tells which server the sign-in was for.
pub const CALLBACK_PATH: &str = "/callback";

/// The folder in the user's home that keeps usemcpkit's files.
pub const HOME_FOLDER: &str = ".usemcpkit";

/// The file in that folder that keeps registered clients and tokens.
pub const CREDENTIALS_FILE: &str = "credentials.toml";

/// Overrides the folder that keeps usemcpkit's files.
pub const HOME_VARIABLE: &str = "USEMCPKIT_HOME";

/// The timeout of every request made to a server, in seconds, unless the definition of the server says otherwise.
pub const REQUEST_TIMEOUT_SECONDS: u64 = 30;

/// How long a tool call waits for the user to finish a sign-in, in seconds, unless the definition of the server says
/// otherwise.
pub const CONNECT_WAIT_SECONDS: u64 = 180;

/// How often a waiting tool call looks for the saved token, in milliseconds.
pub const CONNECT_POLL_MILLISECONDS: u64 = 1000;
