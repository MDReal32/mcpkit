use crate::web::WebError;

/// How a redirect ended, and which server it was for when that is known.
#[derive(Debug)]
pub struct FinishedConnection {
    pub server: Option<String>,
    pub result: Result<(), WebError>,
}
