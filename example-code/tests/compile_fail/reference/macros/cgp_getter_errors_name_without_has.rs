//! `docs/reference/fields/cgp_getter.md`, *Errors*: the provider trait has a default name only
//! after `Has`.

use cgp::prelude::*;

#[cgp_getter]
pub trait Dimensions {
    fn width(&self) -> &f64;
}

fn main() {}
