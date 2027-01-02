//! `docs/reference/components/cgp_impl.md`, *Errors*: `new` cannot declare a const parameter.
//! This is an open bug.

use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_impl(new Fill<N>)]
impl<const N: usize> AreaCalculator {
    fn area(&self) -> f64 {
        N as f64
    }
}

fn main() {}
