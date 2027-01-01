//! `docs/reference/extensible-data/shapes/enum.md`, *Errors*: one alias for each row of the
//! table.

use cgp::prelude::*;

pub type Attribute = Enum! { #[default] A };

pub type Visibility = Enum! { pub A };

pub type Discriminant = Enum! { A = 1 };

pub type Duplicate = Enum! { A, A };

pub type Keyword = Enum! { type(u8) };

pub type TypeInBraces = Enum! { V { u8 } };

pub type NameInParentheses = Enum! { V(a: u8) };

fn main() {}
