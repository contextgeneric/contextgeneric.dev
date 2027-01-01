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

pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[derive(HasField)]
pub struct PlainRectangle {
    pub width: f64,
    pub height: f64,
}

#[derive(HasField)]
pub struct ScaledRectangle {
    pub width: f64,
    pub height: f64,
    pub scale_factor: f64,
}

#[derive(HasField)]
pub struct ScaledRectangleIn2dSpace {
    pub width: f64,
    pub height: f64,
    pub scale_factor: f64,
    pub pos_x: f64,
    pub pos_y: f64,
}

#[derive(HasField)]
pub struct PlainCircle {
    pub radius: f64,
}

#[derive(HasField)]
pub struct ScaledCircle {
    pub radius: f64,
    pub scale_factor: f64,
}

#[cgp_fn]
#[uses(CanCalculateArea)]
pub fn scaled_area(&self, #[implicit] scale_factor: f64) -> f64 {
    self.area() * scale_factor * scale_factor
}

impl<Context> CanCalculateArea for Context
where
    Self: RectangleArea,
{
    fn area(&self) -> f64 {
        self.rectangle_area()
    }
}

impl<Context> CanCalculateArea for Context
where
    Self: CircleArea,
{
    fn area(&self) -> f64 {
        self.circle_area()
    }
}

fn main() {}

// `docs/tutorials/area-calculation/static-dispatch.md`, under *Overlapping implementations*: a type
// could have the fields of both shapes, so Rust rejects the second blanket implementation.
