//! `docs/reference/fields/cgp_auto_getter.md`, *Errors*: a getter never clones.

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> String;
}

fn main() {}
