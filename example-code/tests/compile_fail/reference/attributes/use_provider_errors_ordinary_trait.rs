//! `docs/reference/dependencies/use_provider.md`, *Errors*: the macro adds the context to an
//! ordinary trait too.

use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_impl(new Forward<Inner>)]
#[use_provider(Inner: Clone)]
impl<Inner> AreaCalculator {
    fn area(&self) -> f64 {
        1.0
    }
}

fn main() {}
