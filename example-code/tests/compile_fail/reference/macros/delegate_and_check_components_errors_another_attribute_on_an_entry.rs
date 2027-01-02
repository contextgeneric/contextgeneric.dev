//! `docs/reference/checking/delegate_and_check_components.md`, *Formal grammar*: an entry takes
//! the two attributes alone.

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

// error: Expected either `#[skip_check]` or `#[check_params]` attribute for specifying the check generics
delegate_and_check_components! {
    Rectangle {
        #[allow(unused)]
        AreaCalculatorComponent: RectangleArea,
    }
}

fn main() {}
