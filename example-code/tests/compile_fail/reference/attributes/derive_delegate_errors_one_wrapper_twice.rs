//! `docs/reference/wiring/derive_delegate.md`, *Forms*: two attributes with the same wrapper.

use cgp::prelude::*;

#[cgp_component(Computer)]
#[derive_delegate(UseDelegate<Code>)]
#[derive_delegate(UseDelegate<Input>)]
pub trait CanCompute<Code, Input> {
    fn compute(&self, code: PhantomData<Code>, input: Input);
}

fn main() {}
