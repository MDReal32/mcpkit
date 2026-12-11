use usemcpkit_auth::ClientDetails;

/// What usemcpkit tells an authorization server about itself: its homepage, which is the project repository. A logo,
/// terms and privacy page are added here once they exist.
pub fn client_details() -> ClientDetails {
    ClientDetails {
        client_uri: Some(String::from(env!("CARGO_PKG_REPOSITORY"))),
        ..ClientDetails::default()
    }
}
