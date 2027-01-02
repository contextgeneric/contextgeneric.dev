//! `docs/reference/components/cgp_component.md`, *Items of the trait*: only the last type parameter can be
//! unsized.

use cgp::prelude::*;

#[cgp_component(Converter)]
pub trait CanConvert<From: ?Sized, To> {
    fn convert(&self, from: &From) -> To;
}

fn main() {}
