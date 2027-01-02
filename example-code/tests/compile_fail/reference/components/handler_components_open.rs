//! `docs/reference/handlers/components/index.md`, *Rules for the group*: the namespace has a
//! route for the key.

use cgp::prelude::*;

use cgp::extra::handler::{Computer, ComputerComponent};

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
        open ComputerComponent;

        @ComputerComponent.<Code> Code.f64: Calibrate,
    }
}

fn main() {}
