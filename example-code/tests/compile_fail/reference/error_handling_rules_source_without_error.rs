use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

#[cgp_fn]
#[handle_error(String)]
pub fn check_port(&self, port: u16) -> Result<u16, Error> {
    port.checked_sub(1).ok_or("port 0 is reserved".to_owned()).raise_error()
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
    }
}

fn main() {
    let _ = App.check_port(0);
}
