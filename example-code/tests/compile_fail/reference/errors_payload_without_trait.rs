use cgp::prelude::*;

#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}

pub struct Circle {
    pub radius: f64,
}

pub struct Square {
    pub side: f64,
}

impl HasArea for Circle {
    fn area(&self) -> f64 {
        core::f64::consts::PI * self.radius * self.radius
    }
}

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
}

fn main() {
    let shape = Shape::Square(Square { side: 2.0 });
    println!("{}", shape.area());
}
