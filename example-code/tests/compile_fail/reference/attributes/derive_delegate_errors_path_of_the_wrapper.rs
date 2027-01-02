//! `docs/reference/wiring/derive_delegate.md`, *Forms*: the wrapper is a single word.

use cgp::prelude::*;

#[cgp_component(Computer)]
#[derive_delegate(cgp::prelude::UseDelegate<Code>)]
pub trait CanCompute<Code, Input> {
    fn compute(&self, code: PhantomData<Code>, input: Input);
}

fn main() {}
