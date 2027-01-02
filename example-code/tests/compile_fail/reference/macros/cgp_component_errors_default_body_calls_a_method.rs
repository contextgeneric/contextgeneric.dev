//! `docs/reference/components/cgp_component.md`, *Errors*: a default body cannot call another method of
//! the trait.

use cgp::prelude::*;

#[cgp_component(Counter)]
pub trait CanCount {
    fn one(&self) -> u32;

    fn two(&self) -> u32 {
        self.one() * 2
    }
}

fn main() {}
