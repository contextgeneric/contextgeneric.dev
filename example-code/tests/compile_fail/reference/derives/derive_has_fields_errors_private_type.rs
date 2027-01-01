//! `docs/reference/extensible-data/shapes/derive_has_fields.md`, *Errors*: the public shape
//! names the type.

use cgp::prelude::*;

struct Secret;

#[derive(HasFields)]
pub struct Account {
    secret: Secret,
}

fn main() {}
