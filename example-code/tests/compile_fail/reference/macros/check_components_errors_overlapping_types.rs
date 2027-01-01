//! `docs/reference/checking/check_components.md`, *Errors*: two types of a list overlap.

use cgp::prelude::*;

pub struct Rectangle;

pub struct Circle;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea<Shape: ?Sized> {
    fn area(&self, shape: &Shape);
}

#[cgp_impl(new AnyArea)]
impl<Shape: ?Sized> AreaCalculator<Shape> {
    fn area(&self, _shape: &Shape) {}
}

pub struct App;

delegate_components! {
    App {
        AreaCalculatorComponent: AnyArea,
    }
}

check_components! {
    App {
        AreaCalculatorComponent: [Vec<u8>, <T> Vec<T>],
    }
}

fn main() {}
