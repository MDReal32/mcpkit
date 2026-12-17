/// One answer of the web app.
#[derive(Debug, PartialEq, Eq)]
pub struct WebResponse {
    pub status: u16,
    pub content_type: &'static str,
    pub body: String,
    pub location: Option<String>,
    /// The server the request was about, when it is known, for the log.
    pub server: Option<String>,
}

impl WebResponse {
    pub fn ok(content_type: &'static str, body: String) -> Self {
        Self {
            status: 200,
            content_type,
            body,
            location: None,
            server: None,
        }
    }

    pub fn text(status: u16, body: &str) -> Self {
        Self {
            status,
            content_type: super::consts::TEXT_TYPE,
            body: String::from(body),
            location: None,
            server: None,
        }
    }

    pub fn redirect(location: String) -> Self {
        Self {
            status: 302,
            content_type: super::consts::TEXT_TYPE,
            body: String::new(),
            location: Some(location),
            server: None,
        }
    }

    pub fn with_server(mut self, server: Option<String>) -> Self {
        self.server = server;
        self
    }
}
