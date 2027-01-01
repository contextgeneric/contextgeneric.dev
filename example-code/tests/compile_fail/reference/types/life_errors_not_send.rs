//! `docs/reference/type-level/life.md`, *Forms*: the provider struct has a `Life`.

use cgp::prelude::*;

#[cgp_component(TextGetter)]
pub trait HasText<'a> {
    fn text(&self) -> &'a str;
}

#[cgp_impl(new ReturnEmpty<'a>)]
impl<'a> TextGetter<'a> {
    fn text(&self) -> &'a str {
        ""
    }
}

pub fn assert_send<Provider: Send>() {}

pub fn check() {
    assert_send::<ReturnEmpty<'static>>();
}

fn main() {}
