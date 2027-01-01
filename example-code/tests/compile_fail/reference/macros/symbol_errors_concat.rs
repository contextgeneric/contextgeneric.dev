//! `docs/reference/type-level/symbol.md`, *Forms*: Rust does not expand the inner macro first.

use cgp::prelude::*;

pub type Tag = Symbol!(concat!("first", "_name"));

fn main() {}
