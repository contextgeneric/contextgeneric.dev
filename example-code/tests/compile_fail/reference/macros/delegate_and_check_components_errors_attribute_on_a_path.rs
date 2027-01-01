//! `docs/reference/checking/delegate_and_check_components.md`, *Where the attributes stand*: an
//! entry without a check takes no attribute.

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

// error: unsupported attribute: skip_check
delegate_and_check_components! {
    Rectangle {
        AreaCalculatorComponent => @shared,

        #[skip_check]
        @shared: RectangleArea,
    }
}

fn main() {}
