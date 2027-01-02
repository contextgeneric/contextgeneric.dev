//! `docs/reference/abstract-types/cgp_type.md`, *Types that it does not take*: the type is
//! sized.

use cgp::prelude::*;

#[cgp_type]
pub trait HasTextType {
    type Text: ?Sized;
}

fn main() {}
