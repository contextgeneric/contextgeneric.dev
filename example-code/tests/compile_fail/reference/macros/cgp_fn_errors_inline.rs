use cgp::prelude::*;

#[cgp_fn]
#[inline]
pub fn rectangle_area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
    width * height
}

fn main() {}
