//! `docs/reference/extensible-data/shapes/struct.md`, *Errors*: `#[use_type]` does not look
//! into the body.

use cgp::prelude::*;

#[cgp_fn]
#[use_type(HasErrorType.Error)]
pub fn report(&self, _entry: Struct! { error: Error }) {}

fn main() {}
