use std::error::Error;

use tiny_http::Server;

use super::serve_requests::serve_requests;
use super::web_app::WebApp;

/// Serves the permissions web app until the process stops. Blocks.
pub fn serve_web_app(address: &str, app: &WebApp) -> Result<(), Box<dyn Error + Send + Sync>> {
    serve_requests(Server::http(address)?, app);
    Ok(())
}
