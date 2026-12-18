mod arguments;
mod definitions;
mod home;
mod log;
mod runtime;
mod serve;
mod web;

use std::error::Error;
use std::rc::Rc;

use clap::Parser;

use crate::arguments::{Cli, Command};
use crate::home::runtime_folder;
use crate::serve::{Gateway, run_stdio};
use crate::web::{WEB_HOST, build_web_app, serve_web_app};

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
            run_stdio(&Rc::new(Gateway::new(
                build_web_app(&address)?,
                address,
                runtime_folder()?,
            )))
        }
    }
}
