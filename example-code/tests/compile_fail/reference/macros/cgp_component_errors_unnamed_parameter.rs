//! `docs/reference/components/cgp_component.md`, *Items of the trait*: the macro rejects a `_`
//! method parameter, because the generated impls forward each argument by name.

use cgp::prelude::*;

#[cgp_component(Counter)]
pub trait CanCount {
    fn count(&self, _: u32) -> u32;
}

fn main() {}
