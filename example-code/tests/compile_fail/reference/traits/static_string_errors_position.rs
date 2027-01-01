//! `docs/reference/type-level/static_string.md`, *Forms*: an `Index` has no text as a constant.

use cgp::prelude::*;

use cgp::core::field::traits::StaticString;
use cgp::core::field::types::Index;

pub const FIRST: &str = <Index<0> as StaticString>::VALUE;

fn main() {}
