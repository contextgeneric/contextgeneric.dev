//! `docs/reference/wiring/delegate_components.md`, *Attributes*: an entry takes no attribute.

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

// error: unsupported attribute: allow
delegate_components! {
    App {
        #[allow(unused)]
        AreaCalculatorComponent: RectangleArea,
    }
}

fn main() {}
