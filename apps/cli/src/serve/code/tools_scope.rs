/// What `codemode.tools` lists: the tools of one server, or only those whose names start with a prefix.
#[derive(Debug, PartialEq, Eq)]
pub struct ToolsScope {
    pub server: String,
    pub prefix: Option<String>,
}
