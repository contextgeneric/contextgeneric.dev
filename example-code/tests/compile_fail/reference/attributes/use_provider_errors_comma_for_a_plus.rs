//! `docs/reference/dependencies/use_provider.md`, *Errors*: behind a comma, the macro expects
//! another provider.

use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_component(PerimeterCalculator)]
pub trait CanCalculatePerimeter {
    fn perimeter(&self) -> f64;
}

#[cgp_impl(new Forward<Inner>)]
#[use_provider(Inner: AreaCalculator, PerimeterCalculator)]
impl<Inner> AreaCalculator {
    fn area(&self) -> f64 {
        Inner::area(self)
    }
}

fn main() {}
