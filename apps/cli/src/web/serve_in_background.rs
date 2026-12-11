use std::sync::Arc;
use std::thread;

use tiny_http::Server;

use super::serve_requests::serve_requests;
use super::web_app::WebApp;

/// Serves the web app on a thread. Returns false when the address is taken, which means another usemcpkit already
/// serves it.
pub fn serve_in_background(address: &str, app: Arc<WebApp>) -> bool {
    let Ok(server) = Server::http(address) else {
        return false;
    };
    thread::spawn(move || serve_requests(server, &app));
    true
}
