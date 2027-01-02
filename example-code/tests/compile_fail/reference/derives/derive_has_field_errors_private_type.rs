//! `docs/reference/fields/derive_has_field.md`, *Errors*: the impl shows the type of each
//! field.

use cgp::prelude::*;

struct Secret;

#[derive(HasField)]
pub struct Account {
    pub(crate) secret: Secret,
}

fn main() {}
