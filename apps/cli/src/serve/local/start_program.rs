use std::time::Duration;

use usemcpkit_upstream::LocalClient;

use super::install_note::install_note;
use super::running_program::RunningProgram;
use crate::definitions::REQUEST_TIMEOUT_SECONDS;
use crate::log::{LogLevel, log_event};
use crate::runtime::{ensure_program, program_command};
use crate::serve::protocol::Progress;
use usemcpkit_manifest::LocalProgram;

use crate::serve::sites::SiteTarget;
use crate::serve::{Gateway, ServeError};
use crate::web::host_url;

/// Starts the local program of a site with its host and token, installing it first when it is not there. Returns the
/// note the user gets when it was installed.
pub fn start_program(
    gateway: &Gateway,
    site: &SiteTarget,
    program: &LocalProgram,
    progress: &Progress,
) -> Result<(RunningProgram, Option<String>), ServeError> {
    let mut note = None;
    let executable = ensure_program(&gateway.web.http, &gateway.runtime, program, || {
        let text = install_note(&program.package, &site.name);
        log_event(LogLevel::Info, Some(&site.name), &text);
        progress.report(&text);
        note = Some(text);
    })?;
    let url = host_url(&site.host.host, "");
    let command = program_command(
        &executable,
        &gateway.runtime,
        &[
            (&program.url_variable, &url),
            (&program.token_variable, &site.host.token),
        ],
    );
    let timeout = Duration::from_secs(site.definition.request_seconds().unwrap_or(REQUEST_TIMEOUT_SECONDS));
    let client = LocalClient::open(command, timeout)?;
    let running = RunningProgram {
        host: site.host.clone(),
        client,
    };
    Ok((running, note))
}
