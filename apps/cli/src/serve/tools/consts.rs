/// The tool whose code finds servers and tools but cannot call them.
pub const SEARCH_TOOL: &str = "search";

/// The tool whose code may also call the tools.
pub const EXECUTE_TOOL: &str = "execute";

/// The one argument of both tools: the JavaScript to run.
pub const CODE_ARGUMENT: &str = "code";

pub const CODE_ARGUMENT_DESCRIPTION: &str = "An async arrow function, such as async () => { ... }";

pub const SANDBOX_NOTE: &str = "It runs in a sandbox with no network or file access. What it returns is structuredContent.result, exactly as returned; \
the text content holds only what it wrote with console.log (cut at about 24000 characters) or the error it threw. Return only what is needed.";

pub const SEARCH_INTRO: &str = "Finds the tools of the servers below by running JavaScript: write an async arrow function, \
such as async () => { ... }.";

pub const SEARCH_API: &str = "In the code:
- codemode.servers(): Promise<{ id: string, description: string, products?: { name: string, title: string }[] }[]>, \
products being what a self-hosted site can be added for
- codemode.tools(server: string): Promise<{ id: string, description: string, inputSchema: object }[]>, the tools of one \
server, or, given the start of a tool id instead of a server (codemode.tools(\"github:list_\")), the tools whose ids \
start with it. A server that is not connected opens its sign-in in the browser first.";

pub const SEARCH_EXAMPLE: &str = "Example:
async () => {
  const tools = await codemode.tools(\"github\");
  return tools.filter((tool) => /branch/.test(tool.id)).map(({ id, description }) => ({ id, description }));
}";

pub const SERVERS_HEADING: &str = "Servers:";

pub const EXECUTE_INTRO: &str = "Calls the tools of the servers by running JavaScript: write an async arrow function, \
such as async () => { ... }. Find a tool's id and input schema with the search tool first.";

pub const EXECUTE_API: &str = "In the code, besides everything the search tool offers:
- codemode.call(id: string, args?: object): Promise<any>, runs a tool and resolves to its result (JSON text comes back \
parsed); a tool that fails throws an Error.
- codemode.addSite(server: string, site: { host: string, name?: string, product?: string }): Promise<{ id: string, \
served: boolean }>, when the user asks to add their own host (such as a self-managed GitLab): opens the page's add form \
in the browser, prefilled; the user creates and enters the token there and saves, never in the chat. Resolves to the \
new server id (\"gitlab/company\"), and whether its tools are served yet. product is needed only when the server has \
several.
Chain calls, loop and filter in the code, and return only what is needed.";

pub const EXECUTE_EXAMPLE: &str = "Example:
async () => {
  const branches = await codemode.call(\"github:list_branches\", { owner: \"octocat\", repo: \"hello-world\" });
  return branches.map((branch) => branch.name);
}";
