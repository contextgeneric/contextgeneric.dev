use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
#[derive_dispatch]
pub trait CanCalculateArea<Shape> {
    fn calculate_area(&self, #[dispatch] shape: &Shape) -> f64;
}

#[derive(CgpData)]
pub enum AnyShape {
    Circle(Circle),
    Rectangle(Rectangle),
}

pub struct Circle {
    pub radius: f64,
}

pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

#[cgp_impl(new CircleArea)]
impl AreaCalculator<Circle> {
    fn calculate_area(&self, shape: &Circle) -> f64 {
        core::f64::consts::PI * shape.radius * shape.radius
    }
}

pub struct App;

delegate_components! {
    App {
        open AreaCalculatorComponent;

        @AreaCalculatorComponent.Circle: CircleArea,
        @AreaCalculatorComponent.AnyShape: UseDispatch,
    }
}

check_components! {
    App {
        AreaCalculatorComponent: AnyShape,
    }
}

fn main() {}
