//! `docs/reference/fields/mref.md`, *Errors*: `MRef` has no `PartialEq`. This is an open bug.

use cgp::prelude::*;

use cgp::core::field::types::MRef;

pub fn same(first: MRef<'_, String>, second: MRef<'_, String>) -> bool {
    first == second
}

fn main() {}
