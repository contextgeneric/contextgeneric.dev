//! `docs/reference/checking/delegate_and_check_components.md`, *the opening*: the macro looks
//! for the fields in a shared table.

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

// error[E0277]: `GeometryComponents: CanUseComponent<AreaCalculatorComponent>` is not satisfied
delegate_and_check_components! {
    new GeometryComponents {
        AreaCalculatorComponent: RectangleArea,
    }
}

fn main() {}
