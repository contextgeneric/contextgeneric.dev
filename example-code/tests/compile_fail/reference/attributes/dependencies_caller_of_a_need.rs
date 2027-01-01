//! `docs/reference/dependencies/index.md`, *Needs and promises*: a caller cannot use a trait
//! that `#[uses]` names.

use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_fn]
#[uses(CanCalculateArea)]
pub fn carpet_cost(&self, #[implicit] price: f64) -> f64 {
    self.area() * price
}

pub fn area_of<T: CarpetCost>(room: &T) -> f64 {
    room.area()
}

fn main() {}
