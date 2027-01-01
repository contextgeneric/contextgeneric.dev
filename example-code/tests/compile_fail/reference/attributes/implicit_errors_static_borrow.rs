//! `docs/reference/fields/implicit.md`, *The type of the argument*: the macro takes the
//! reference as a borrow of the field.

use cgp::prelude::*;

#[cgp_fn]
pub fn label_of(&self, #[implicit] label: &'static str) -> &'static str {
    label
}

fn main() {}
