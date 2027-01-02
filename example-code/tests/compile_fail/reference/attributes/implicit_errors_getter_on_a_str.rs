//! `docs/reference/fields/implicit.md`, *Getters*: a `&str` argument takes no getter.

use cgp::prelude::*;

use cgp::core::field::impls::UseField;

#[cgp_fn]
pub fn greeting(&self, #[implicit(UseField<Symbol!("first_name")>)] name: &str) -> String {
    format!("Hello, {name}!")
}

fn main() {}
