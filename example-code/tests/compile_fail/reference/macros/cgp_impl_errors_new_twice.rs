//! `docs/reference/components/cgp_impl.md`, *The provider*: a second `new` declares the struct
//! again.

use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_component(PerimeterCalculator)]
pub trait CanCalculatePerimeter {
    fn perimeter(&self) -> f64;
}

#[cgp_impl(new UnitSquare)]
impl AreaCalculator {
    fn area(&self) -> f64 {
        1.0
    }
}

#[cgp_impl(new UnitSquare)]
impl PerimeterCalculator {
    fn perimeter(&self) -> f64 {
        4.0
    }
}

fn main() {}
