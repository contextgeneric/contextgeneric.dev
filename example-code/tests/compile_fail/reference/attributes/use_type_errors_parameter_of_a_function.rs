//! `docs/reference/abstract-types/use_type.md`, *Errors*: a parameter of a function has the
//! name of the import.

use cgp::prelude::*;

#[cgp_fn]
#[use_type(HasErrorType.Error)]
pub fn run<Error>(&self, error: Error) {
    drop(error)
}

fn main() {}
