//! `docs/reference/handlers/combinators/try_promote.md`, *Forms*: the error of `App` is
//! `anyhow::Error`.

use cgp::prelude::*;

use cgp::extra::handler::{Computer, ComputerComponent, TryComputerComponent, TryPromote};
use cgp_error_anyhow::UseAnyhowError;

#[cgp_impl(new Halve)]
impl<Code> Computer<Code, u8> {
    type Output = Result<u8, String>;

    fn compute(&self, _code: PhantomData<Code>, input: u8) -> Result<u8, String> {
        Ok(input / 2)
    }
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.TryComputerComponent: TryPromote<Halve>,
    }
}

check_components! {
    App {
        TryComputerComponent: ((), u8),
    }
}

fn main() {}
