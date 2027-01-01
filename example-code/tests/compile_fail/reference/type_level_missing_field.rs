//! `docs/reference/type-level/index.md`, *Example*: the error spells out both names.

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
    pub height: f64,
}

delegate_and_check_components! {
    Rectangle {
        AreaCalculatorComponent: RectangleArea,
    }
}

fn main() {}
