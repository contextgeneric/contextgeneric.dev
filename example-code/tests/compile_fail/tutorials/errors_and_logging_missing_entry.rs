use std::num::ParseIntError;

use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

#[cgp_fn]
#[handle_error]
pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    if raw.is_empty() {
        return Err(raise_error!("no port given"));
    }

    raw.parse()
        .raise_and_wrap_error::<ParseIntError>("invalid port {raw:?}")
}

#[cgp_fn]
#[uses(ParsePort)]
#[handle_error]
#[handle_log]
pub fn parse_address(&self, raw: &str) -> Result<(String, u16), Error> {
    let Some((host, port)) = raw.rsplit_once(':') else {
        return Err(raise_error!("expected host:port, found {raw:?}"));
    };

    let port = self.parse_port(port).wrap_error("in the address {raw:?}")?;
    log_info!(%host, port = port; "parsed the address");

    Ok((host.to_owned(), port))
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
    }
}

fn main() -> anyhow::Result<()> {
    let raw = std::env::args().nth(1).unwrap_or_default();

    let (host, port) = App.parse_address(&raw)?;
    println!("host: {host}, port: {port}");

    Ok(())
}

// `docs/tutorials/errors-and-logging.md`, under *Log a line*: `parse_address` logs, and the table
// has no entry for `@cgp.core.log`. The explanation is at the end, so that the line numbers match
// a reader's file.
