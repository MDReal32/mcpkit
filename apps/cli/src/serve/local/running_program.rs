use usemcpkit_auth::StoredHost;
use usemcpkit_upstream::LocalClient;

/// A local program that serves one site, with the host and token it was started with.
#[derive(Debug)]
pub struct RunningProgram {
    pub host: StoredHost,
    pub client: LocalClient,
}
