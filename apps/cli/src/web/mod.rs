mod add_form;
mod build_web_app;
mod connection;
mod consts;
mod http;
mod self_hosted;
mod servers;
#[cfg(test)]
mod test_app;
mod web_app;
mod web_error;

pub use add_form::FormSessionState;
pub use build_web_app::build_web_app;
pub use consts::{DEFAULT_WEB_PORT, WEB_HOST};
pub use http::{serve_in_background, serve_web_app};
pub use self_hosted::host_url;
#[cfg(test)]
pub use test_app::test_app;
pub use web_app::WebApp;
pub use web_error::WebError;
