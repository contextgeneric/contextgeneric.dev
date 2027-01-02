//! `docs/reference/components/cgp_impl.md`, *Errors*: `self.one()` asks the context for the method.

use cgp::prelude::*;

#[cgp_component(Counter)]
pub trait CanCount {
    fn one(&self) -> u32;

    fn two(&self) -> u32;
}

#[cgp_impl(new CountInPairs)]
impl Counter {
    fn one(&self) -> u32 {
        1
    }

    fn two(&self) -> u32 {
        self.one() * 2
    }
}

fn main() {}
