//! `docs/reference/extensible-data/shapes/derive_has_fields.md`, *Errors*: `to_fields` would
//! move the fields out.

use cgp::prelude::*;

#[derive(HasFields)]
pub struct Session {
    pub token: String,
}

impl Drop for Session {
    fn drop(&mut self) {}
}

fn main() {}
