//! `docs/reference/wiring/delegate_components.md`, *Errors*: two entries for one key.

use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_component(PerimeterCalculator)]
pub trait CanCalculatePerimeter {
    fn perimeter(&self) -> f64;
}

#[cgp_impl(new RectangleArea)]
impl AreaCalculator {
    fn area(&self) -> f64 {
        1.0
    }
}

pub struct App;

// error[E0119]: conflicting implementations, reported for both impls of the later entry
delegate_components! {
    App {
        open AreaCalculatorComponent;

        AreaCalculatorComponent: RectangleArea,
    }
}

fn main() {}
