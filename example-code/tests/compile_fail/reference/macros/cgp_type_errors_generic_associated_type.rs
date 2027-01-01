//! `docs/reference/abstract-types/cgp_type.md`, *Types that it does not take*: the type has no
//! parameters.

use cgp::prelude::*;

#[cgp_type]
pub trait HasContainerType {
    type Container<T>;
}

fn main() {}
