use std::sync::Arc;
use std::sync::atomic::Ordering;

use crate::web::serve_in_background;

use super::gateway::Gateway;

/// Makes sure some usemcpkit serves the web app that receives the sign-in redirect: this one when the address is
/// free, otherwise the one that already holds it.
pub fn ensure_web_app(gateway: &Gateway) {
    if gateway.serving.load(Ordering::SeqCst) {
        return;
    }
    if serve_in_background(&gateway.address, Arc::clone(&gateway.web)) {
        gateway.serving.store(true, Ordering::SeqCst);
    }
}
