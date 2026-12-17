/// The query of the redirect the authorization server sends the user back with.
#[derive(Debug, Default)]
pub struct CallbackQuery {
    pub code: Option<String>,
    pub state: Option<String>,
    pub error: Option<String>,
    pub iss: Option<String>,
    pub error_description: Option<String>,
}
