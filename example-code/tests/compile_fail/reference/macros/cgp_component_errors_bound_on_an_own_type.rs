//! `docs/reference/components/cgp_component.md`, *Items of the trait*: a `where` clause cannot name a type of the
//! trait.

use cgp::prelude::*;

#[cgp_component(Measurer)]
pub trait CanMeasure
where
    Self::Size: Clone,
{
    type Size;

    fn measure(&self) -> Self::Size;
}

fn main() {}
