//! `docs/reference/wiring/delegate_components.md`, *Errors*: a path covers every longer path.

use cgp::prelude::*;

#[cgp_component(Computer)]
pub trait CanCompute<Code, Input> {
    fn compute(&self, code: PhantomData<Code>, input: Input);
}

#[cgp_impl(new ComputeAny)]
impl<Code, Input> Computer<Code, Input> {
    fn compute(&self, _code: PhantomData<Code>, _input: Input) {}
}

pub struct Area;

pub struct App;

delegate_components! {
    App {
        open ComputerComponent;

        @ComputerComponent.Area: ComputeAny,
        @ComputerComponent.Area.u8: ComputeAny,
    }
}

fn main() {}
