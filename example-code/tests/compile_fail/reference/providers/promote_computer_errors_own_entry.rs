//! `docs/reference/handlers/combinators/promote_computer.md`, *Forms*: the bundle has no entry
//! for its own component.

use cgp::prelude::*;

use cgp::extra::handler::{Computer, ComputerComponent, PromoteComputer};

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

        @cgp.extra.handler.ComputerComponent: PromoteComputer<Calibrate>,
    }
}

check_components! {
    App {
        ComputerComponent: ((), f64),
    }
}

fn main() {}
