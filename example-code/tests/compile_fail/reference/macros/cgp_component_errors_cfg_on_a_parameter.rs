//! `docs/reference/components/cgp_component.md`, *Items of the trait*: the macro does not support `#[cfg]`, and
//! its impls keep the parameter.

use cgp::prelude::*;

#[cgp_component(Doer)]
pub trait CanDo {
    fn act(&self, #[cfg(any())] count: u32);
}

fn main() {}
