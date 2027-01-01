//! *Dispatching on enum variants*, under *Every variant is covered*: the table has no entry for
//! one of the payloads.

use cgp::prelude::*;

use core::f64::consts::PI;

pub struct Circle {
    pub radius: f64,
}

pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

#[cgp_component(AreaCalculator)]
#[derive_dispatch]
pub trait CanCalculateArea<Shape> {
    fn area(&self, #[dispatch] shape: &Shape) -> f64;
}

#[cgp_impl(new CircleArea)]
impl AreaCalculator<Circle> {
    fn area(&self, circle: &Circle) -> f64 {
        PI * circle.radius * circle.radius
    }
}

#[cgp_impl(new RectangleArea)]
impl AreaCalculator<Rectangle> {
    fn area(&self, rectangle: &Rectangle) -> f64 {
        rectangle.width * rectangle.height
    }
}

use cgp::core::component::UseDispatch;

#[derive(CgpData)]
pub enum AnyShape {
    Circle(Circle),
    Rectangle(Rectangle),
}

pub struct DrawingApp;

delegate_components! {
    DrawingApp {
        open AreaCalculatorComponent;

        @AreaCalculatorComponent.Circle: CircleArea,
        @AreaCalculatorComponent.AnyShape: UseDispatch,
    }
}

check_components! {
    DrawingApp {
        AreaCalculatorComponent: [Circle, AnyShape],
    }
}

fn main() {}
