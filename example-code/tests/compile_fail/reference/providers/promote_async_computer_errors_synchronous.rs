//! `docs/reference/handlers/combinators/promote_async_computer.md`, *Forms*: a synchronous
//! component cannot wait.

use cgp::prelude::*;

use cgp::extra::handler::{
    AsyncComputer, AsyncComputerComponent, ComputerComponent, PromoteAsyncComputer,
};

#[cgp_impl(new PassOn)]
impl<Code> AsyncComputer<Code, f64> {
    type Output = f64;

    async fn compute_async(&self, _code: PhantomData<Code>, input: f64) -> f64 {
        input
    }
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: PromoteAsyncComputer<PassOn>,
    }
}

check_components! {
    App {
        ComputerComponent: ((), f64),
    }
}

fn main() {}
