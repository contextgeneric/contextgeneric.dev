//! `docs/reference/fields/implicit.md`, *Errors*: the bound of the impl would depend on the
//! impl.

use cgp::prelude::*;

#[cgp_component(Counter)]
pub trait CanCount {
    type Output;

    fn count(&self) -> Self::Output;
}

#[cgp_impl(new ReadCount)]
impl Counter {
    type Output = u32;

    fn count(&self, #[implicit] count: Self::Output) -> u32 {
        count
    }
}

fn main() {}
