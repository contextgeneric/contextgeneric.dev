use cgp::prelude::*;

#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}

pub struct Circle {
    pub radius: f64,
}

impl HasArea for Circle {
    fn area(&self) -> f64 {
        core::f64::consts::PI * self.radius * self.radius
    }
}

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Empty,
}

impl HasArea for cgp::core::field::types::Nil {
    fn area(&self) -> f64 {
        0.0
    }
}

fn main() {}
