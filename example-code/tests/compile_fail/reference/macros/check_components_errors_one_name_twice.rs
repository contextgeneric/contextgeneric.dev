//! `docs/reference/checking/check_components.md`, *The name of the check*: two tables in one
//! module have types of the same name.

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

check_components! {
    Rectangle {
        AreaCalculatorComponent,
    }
}

// error[E0428]: the name `__CheckRectangle` is defined multiple times
check_components! {
    Rectangle {
        AreaCalculatorComponent,
    }
}

fn main() {}
