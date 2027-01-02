//! `docs/reference/namespaces/redirect_lookup.md`, *Errors*: the table has no entry for the
//! path.

use cgp::prelude::*;

pub struct Circle {
    pub radius: f64,
}

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea<Shape> {
    fn area(&self, shape: &Shape) -> f64;
}

#[cgp_impl(new CircleArea)]
impl AreaCalculator<Circle> {
    fn area(&self, shape: &Circle) -> f64 {
        core::f64::consts::PI * shape.radius * shape.radius
    }
}

pub struct App;

delegate_components! {
    App {
        open AreaCalculatorComponent;

        @AreaCalculatorComponent.Circle: CircleArea,
    }
}

pub struct Square;

check_components! {
    App {
        AreaCalculatorComponent: Square,
    }
}

fn main() {}
