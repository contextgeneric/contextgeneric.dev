//! `docs/reference/handlers/components/cgp_producer.md`, *Forms*: nothing chooses the `T`.

use cgp::prelude::*;

#[cgp_producer]
pub fn empty<T: Default>() -> T {
    T::default()
}

fn main() {}
