//! `docs/reference/fields/cgp_auto_getter.md`, *The type of the field*: the type needs a trait
//! with one method.

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasName {
    type Name;

    fn name(&self) -> &Self::Name;
    fn nickname(&self) -> &Self::Name;
}

fn main() {}
