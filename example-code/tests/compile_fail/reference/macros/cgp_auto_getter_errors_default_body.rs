//! `docs/reference/fields/cgp_auto_getter.md`, *Errors*: a default body is never used.

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> &str {
        "anonymous"
    }
}

pub struct Anonymous;

pub fn name_of(value: &Anonymous) -> &str {
    value.name()
}

fn main() {}
