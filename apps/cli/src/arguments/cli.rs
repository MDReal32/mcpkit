use clap::Parser;

use super::command::Command;

/// UseMCPKit: one MCP server that includes the others.
#[derive(Debug, Parser)]
#[command(name = "usemcpkit", version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}
