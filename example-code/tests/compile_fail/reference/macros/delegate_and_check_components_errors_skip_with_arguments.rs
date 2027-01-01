//! `docs/reference/checking/delegate_and_check_components.md`, *Formal grammar*:
//! `#[skip_check]` has no arguments.

use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_impl(new RectangleArea)]
impl AreaCalculator {
    fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }
}

#[derive(HasField)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

// error: `#[skip_check]` does not take any arguments
delegate_and_check_components! {
    Rectangle {
        #[skip_check(AreaCalculatorComponent)]
        AreaCalculatorComponent: RectangleArea,
    }
}

fn main() {}
