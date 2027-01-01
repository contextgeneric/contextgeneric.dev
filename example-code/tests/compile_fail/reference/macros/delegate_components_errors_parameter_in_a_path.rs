//! `docs/reference/wiring/delegate_components.md`, *Errors*: a parameter matches every type.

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
        @ComputerComponent.<Code> Code.u8: ComputeAny,
    }
}

fn main() {}
