//! `docs/reference/components/cgp_component.md`, *Items of the trait*: an own type is written `Self::Size`. This
//! is an open bug.

use cgp::prelude::*;

#[cgp_component(Measurer)]
pub trait CanMeasure {
    type Size;

    fn measure(&self) -> <Self as CanMeasure>::Size;
}

fn main() {}
