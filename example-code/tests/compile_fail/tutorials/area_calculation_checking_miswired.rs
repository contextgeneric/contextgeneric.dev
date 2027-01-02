use core::f64::consts::PI;

use cgp::prelude::*;

#[cgp_fn]
pub fn rectangle_area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
    width * height
}

#[cgp_fn]
pub fn circle_area(&self, #[implicit] radius: f64) -> f64 {
    PI * radius * radius
}

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_impl(new RectangleAreaCalculator)]
#[uses(RectangleArea)]
impl AreaCalculator {
    fn area(&self) -> f64 {
        self.rectangle_area()
    }
}

#[cgp_impl(new CircleAreaCalculator)]
#[uses(CircleArea)]
impl AreaCalculator {
    fn area(&self) -> f64 {
        self.circle_area()
    }
}

#[derive(HasField)]
pub struct PlainCircle {
    pub radius: f64,
}

delegate_components! {
    PlainCircle {
        AreaCalculatorComponent: RectangleAreaCalculator,
    }
}

check_components! {
    PlainCircle {
        AreaCalculatorComponent,
    }
}

fn main() {
    let circle = PlainCircle { radius: 2.0 };
    println!("{}", circle.area());
}

// `docs/tutorials/area-calculation/checking.md`, under *A check beside the table*: the circle is
// wired to the provider for rectangles. The explanation is at the end, so that the line numbers
// match a reader's file.
