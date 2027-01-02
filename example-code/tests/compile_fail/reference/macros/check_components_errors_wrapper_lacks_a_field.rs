//! `docs/reference/checking/check_components.md`, *Single providers*: only the wrapper lacks a
//! field.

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

#[cgp_impl(new ScaledArea<Inner>)]
#[use_provider(Inner: AreaCalculator)]
impl<Inner> AreaCalculator {
    fn area(&self, #[implicit] scale: f64) -> f64 {
        Inner::area(self) * scale * scale
    }
}

#[derive(HasField)]
pub struct Room {
    pub width: f64,
    pub height: f64,
}

check_components! {
    #[check_providers(RectangleArea, ScaledArea<RectangleArea>)]
    Room {
        AreaCalculatorComponent,
    }
}

fn main() {}
