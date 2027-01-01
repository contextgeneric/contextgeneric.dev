//! `docs/reference/handlers/components/computer_ref.md`, *From a `Computer`*: the step takes an
//! owned `f64`.

use cgp::prelude::*;

use cgp::extra::handler::{Computer, ComputerComponent, ComputerRefComponent, PromoteComputer};

#[cgp_impl(new Calibrate)]
impl<Code> Computer<Code, f64> {
    type Output = f64;

    fn compute(&self, _code: PhantomData<Code>, celsius: f64, #[implicit] offset: f64) -> f64 {
        celsius + offset
    }
}

#[derive(HasField)]
pub struct App {
    pub offset: f64,
}

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerRefComponent: PromoteComputer<Calibrate>,
    }
}

check_components! {
    App {
        ComputerRefComponent: ((), f64),
    }
}

fn main() {}
