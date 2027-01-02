//! `docs/reference/extensible-data/shapes/struct.md`, *Errors*: one alias for each row of the
//! table.

use cgp::prelude::*;

pub type Attribute = Struct! { #[serde(skip)] name: String };

pub type Visibility = Struct! { pub name: String };

pub type Underscore = Struct! { _: u8 };

pub type Duplicate = Struct! { a: u8, a: u16 };

pub type Mixed = Struct! { a: u8, u16 };

pub type Keyword = Struct! { type: u8 };

pub type Value = Struct! { age: 25 };

fn main() {}
