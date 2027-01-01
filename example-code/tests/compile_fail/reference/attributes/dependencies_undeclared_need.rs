//! `docs/reference/dependencies/index.md`, *Rules for the group*: a call of a trait that no
//! attribute names.

use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_fn]
pub fn carpet_cost(&self, #[implicit] price: f64) -> f64 {
    self.area() * price
}

fn main() {}
