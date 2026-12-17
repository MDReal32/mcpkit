mod build_web_app;
mod bundled_definitions;
mod cli;
mod client_details;
mod consts;
mod credentials_path;
mod embedded_toml_files;
mod serve;
mod web;

use std::error::Error;

use clap::Parser;

use crate::build_web_app::build_web_app;
use crate::cli::{Cli, Command};
use crate::consts::WEB_HOST;
use crate::serve::{Gateway, run_stdio};
use crate::web::serve_web_app;

fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    match Cli::parse().command {
        Command::Permissions { port } => {
            let address = format!("{WEB_HOST}:{port}");
            let app = build_web_app(&address)?;
            println!("Permissions: http://{address}");
            serve_web_app(&address, &app)
        }
        Command::Serve { port } => {
            let address = format!("{WEB_HOST}:{port}");
            run_stdio(&Gateway::new(build_web_app(&address)?, address))
        }
    }
}
