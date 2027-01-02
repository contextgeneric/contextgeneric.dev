//! `docs/reference/checking/check_components.md`, *Errors*: the same check twice.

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

delegate_components! {
    Rectangle {
        AreaCalculatorComponent: RectangleArea,
    }
}

// error[E0119]: the same check listed twice emits two identical impls
check_components! {
    Rectangle {
        [AreaCalculatorComponent, AreaCalculatorComponent],
    }
}

fn main() {}
