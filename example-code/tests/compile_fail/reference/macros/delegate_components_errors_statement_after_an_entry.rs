//! `docs/reference/wiring/delegate_components.md`, *Refused forms*: a statement stands before
//! the entries.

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

// error: expected `:`, on the component the misplaced `open` names
delegate_components! {
    App {
        AreaCalculatorComponent: RectangleArea,

        open PerimeterCalculatorComponent;
    }
}

fn main() {}
