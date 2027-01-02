//! `docs/reference/extensible-data/shapes/derive_has_fields.md`, *Errors*: the derive uses this
//! name.

use cgp::prelude::*;

#[derive(HasFields)]
pub struct Word<'__a> {
    pub text: &'__a str,
}

fn main() {}
