use usemcpkit_auth::ClientDetails;

/// What usemcpkit tells an authorization server about itself besides its name. Nothing yet: a homepage, logo, terms
/// and privacy page are added here once real ones exist.
pub fn client_details() -> Option<ClientDetails> {
    None
}
