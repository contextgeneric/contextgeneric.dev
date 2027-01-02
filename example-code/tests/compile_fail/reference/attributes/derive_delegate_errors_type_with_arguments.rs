//! `docs/reference/wiring/derive_delegate.md`, *Forms*: a key is a parameter, and not a type
//! with arguments.

use cgp::prelude::*;

#[cgp_component(Computer)]
#[derive_delegate(UseDelegate<Vec<Code>>)]
pub trait CanCompute<Code, Input> {
    fn compute(&self, code: PhantomData<Code>, input: Input);
}

fn main() {}
