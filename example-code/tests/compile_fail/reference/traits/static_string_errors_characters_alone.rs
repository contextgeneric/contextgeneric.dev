//! `docs/reference/type-level/chars.md`, *Forms*: the characters lack the length.

use cgp::prelude::*;

use cgp::core::field::traits::StaticString;
use cgp::core::field::types::{Chars, Nil};

pub const NAME: &str = <Chars<'a', Nil> as StaticString>::VALUE;

fn main() {}
