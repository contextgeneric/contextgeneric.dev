//! `docs/reference/handlers/combinators/promote_ref.md`, *To an owned input*: an array has no
//! `Deref`.

use cgp::prelude::*;

use cgp::extra::handler::{ComputerComponent, ComputerRef, ComputerRefComponent, PromoteRef};

#[cgp_impl(new Average)]
impl<Code> ComputerRef<Code, [f64]> {
    type Output = f64;

    fn compute_ref(&self, _code: PhantomData<Code>, readings: &[f64]) -> f64 {
        readings.iter().sum::<f64>() / readings.len() as f64
    }
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: PromoteRef<Average>,
    }
}

check_components! {
    App {
        ComputerComponent: ((), [f64; 2]),
    }
}

fn main() {}
