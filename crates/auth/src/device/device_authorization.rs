/// What a device sign-in asks for.
#[derive(Debug, Clone, Copy)]
pub struct DeviceAuthorization<'a> {
    pub endpoint: &'a str,
    pub client_id: &'a str,
    pub scopes: &'a [String],
}
