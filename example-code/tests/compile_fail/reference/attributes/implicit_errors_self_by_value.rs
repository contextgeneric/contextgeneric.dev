//! `docs/reference/fields/implicit.md`, *Errors*: a read needs a borrow of the context. This is
//! an open bug.

use cgp::prelude::*;

#[cgp_fn]
pub fn into_width(self, #[implicit] width: f64) -> f64
where
    Self: Sized,
{
    width
}

fn main() {}
