//! `docs/reference/components/cgp_component.md`, *Items of the trait*: the macro copies the attribute onto its
//! impls, where Rust rejects it. This is an open bug.

use cgp::prelude::*;

#[cgp_component(Doer)]
#[deprecated]
pub trait CanDo {
    fn act(&self);
}

fn main() {}
