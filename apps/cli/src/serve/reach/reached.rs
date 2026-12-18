/// What work against a server returned, with the note the user gets about this call, such as a first-use install.
#[derive(Debug)]
pub struct Reached<T> {
    pub value: T,
    pub note: Option<String>,
}
