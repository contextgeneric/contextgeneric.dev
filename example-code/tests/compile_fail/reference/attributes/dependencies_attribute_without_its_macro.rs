//! `docs/reference/dependencies/index.md`, *Rules for the group*: the attribute is unknown on
//! an item without a macro that reads it.

use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[uses(CanCalculateArea)]
pub fn carpet_cost(price: f64) -> f64 {
    price
}

fn main() {}
