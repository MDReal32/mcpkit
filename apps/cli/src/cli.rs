use clap::{Parser, Subcommand};

/// UseMCPKit: one MCP server that includes the others.
#[derive(Debug, Parser)]
#[command(name = "usemcpkit", version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

/// The commands of the CLI.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Open the permissions web app: every server, its sign-in state, connect and reconnect.
    Permissions {
        /// The port to listen on.
        #[arg(long, env = "USEMCPKIT_WEB_PORT", default_value_t = crate::consts::DEFAULT_WEB_PORT)]
        port: u16,
    },
    /// Run the MCP server over standard input and output: `search` and `execute` for every server.
    Serve {
        /// The port of the sign-in page that opens when a server is not connected.
        #[arg(long, env = "USEMCPKIT_WEB_PORT", default_value_t = crate::consts::DEFAULT_WEB_PORT)]
        port: u16,
    },
}
