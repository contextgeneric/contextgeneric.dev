//! `docs/reference/handlers/components/index.md`, *Rules for the group*: two traits have the
//! method.

use cgp::prelude::*;

use cgp::extra::handler::{CanCompute, Computer, ComputerComponent};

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

        @cgp.extra.handler.ComputerComponent: Calibrate,
    }
}

pub fn call(app: &App) {
    App::compute(app, PhantomData::<()>, 21.5);
}

fn main() {}
