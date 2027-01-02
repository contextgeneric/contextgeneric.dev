//! `docs/reference/handlers/components/cgp_computer.md`, *Fallible functions*: the error of
//! `App` is `anyhow::Error`.

use cgp::prelude::*;

use cgp::extra::handler::TryComputerComponent;
use cgp_error_anyhow::UseAnyhowError;

#[cgp_computer]
pub fn check(value: u8) -> Result<u8, String> {
    Ok(value)
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.TryComputerComponent: Check,
    }
}

check_components! {
    App {
        TryComputerComponent: ((), u8),
    }
}

fn main() {}
