/// How a run ended: the JSON of what the code returned (`None` when nothing), or its error; with what it logged.
#[derive(Debug)]
pub struct CodeRun {
    pub result: Result<Option<String>, String>,
    pub logs: Vec<String>,
    /// Notes to the user, such as a first-use install, shown before everything else.
    pub notes: Vec<String>,
}
