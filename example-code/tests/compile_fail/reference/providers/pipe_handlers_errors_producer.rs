//! `docs/reference/handlers/combinators/pipe_handlers.md`, *A value at the start*: a producer
//! written by hand needs its promotion.

use cgp::prelude::*;

use cgp::extra::handler::{ComputerComponent, PipeHandlers, Producer, ProducerComponent};

#[cgp_impl(new Altitude)]
impl<Code> Producer<Code> {
    type Output = f64;

    fn produce(&self, _code: PhantomData<Code>, #[implicit] altitude: f64) -> f64 {
        altitude
    }
}

#[cgp_computer]
pub fn show_feet(metres: f64) -> String {
    format!("{:.0} ft", metres * 3.28084)
}

#[derive(HasField)]
pub struct App {
    pub altitude: f64,
}

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: PipeHandlers<Product![Altitude, ShowFeet]>,
    }
}

check_components! {
    App {
        ComputerComponent: ((), ()),
    }
}

fn main() {}
