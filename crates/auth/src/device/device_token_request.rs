use super::device_code::DeviceCode;

/// What the app polls the token endpoint with while the user approves.
#[derive(Debug, Clone, Copy)]
pub struct DeviceTokenRequest<'a> {
    pub token_endpoint: &'a str,
    pub client_id: &'a str,
    pub code: &'a DeviceCode,
}
