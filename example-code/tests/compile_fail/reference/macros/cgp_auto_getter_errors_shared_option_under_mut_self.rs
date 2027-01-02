//! `docs/reference/fields/cgp_auto_getter.md`, *Errors*: the macro converts by the receiver.
//! This is an open bug.

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasMaybe {
    fn maybe(&mut self) -> Option<&u32>;
}

fn main() {}
