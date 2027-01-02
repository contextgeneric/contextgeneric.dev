//! `docs/reference/handlers/components/computer.md`, *A handler in a field*: `UseField` is no
//! `TryComputer`.

use cgp::prelude::*;

use cgp::core::field::impls::UseField;
use cgp::extra::handler::TryComputerComponent;
use cgp_error_anyhow::UseAnyhowError;

#[cgp_computer]
pub fn double(value: u64) -> u64 {
    value * 2
}

pub struct Inner;

delegate_components! {
    Inner {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.TryComputerComponent: Double,
    }
}

#[derive(HasField)]
pub struct App {
    pub inner: Inner,
}

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.TryComputerComponent: UseField<Symbol!("inner")>,
    }
}

check_components! {
    App {
        TryComputerComponent: ((), u64),
    }
}

fn main() {}
