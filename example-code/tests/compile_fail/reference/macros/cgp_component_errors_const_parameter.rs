//! `docs/reference/components/cgp_component.md`, *Items of the trait*: a const generic
//! parameter on the trait is rejected by the macro.

use cgp::prelude::*;

#[cgp_component(BufferProvider)]
pub trait CanBuffer<const N: usize> {
    fn buffer(&self) -> [u8; N];
}

fn main() {}
