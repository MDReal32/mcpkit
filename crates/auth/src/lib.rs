//! OAuth for MCP servers: discovery, dynamic client registration, PKCE and device sign-in and the saved credentials.

mod auth_error;
mod authorization;
mod checked;
mod credentials;
mod device;
mod registration;
mod server_discovery;
mod token;
mod unix_now;

pub use auth_error::AuthError;
pub use authorization::{AuthorizationRequest, Pkce, build_authorization_request, random_token};
pub use credentials::{CredentialStore, SelfHostedSite, StoredClient, StoredHost};
pub use device::{DeviceAuthorization, DeviceCode, DeviceTokenRequest, poll_device_token, request_device_code};
pub use registration::{ClientDetails, RegisteredClient, register_client};
pub use server_discovery::{AuthorizationServer, Discovery, discover, well_known_url};
pub use token::{CodeExchange, ConnectionState, StoredToken, TokenRefresh, exchange_code, refresh_token};
pub use unix_now::unix_now;
