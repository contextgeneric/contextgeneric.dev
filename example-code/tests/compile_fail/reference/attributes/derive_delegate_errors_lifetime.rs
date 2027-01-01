//! `docs/reference/wiring/derive_delegate.md`, *Forms*: a key is not a lifetime.

use cgp::prelude::*;

#[cgp_component(Reader)]
#[derive_delegate(UseDelegate<'a>)]
pub trait CanRead<'a> {
    fn read(&self, text: &'a str);
}

fn main() {}
