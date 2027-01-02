//! `docs/reference/components/cgp_component.md`, *Items of the trait*: the macro copies a default onto its
//! impls, where Rust rejects it. This is an open bug.

use cgp::prelude::*;

#[cgp_component(Converter)]
pub trait CanConvert<T = u32> {
    fn convert(&self, value: T) -> u64;
}

fn main() {}
