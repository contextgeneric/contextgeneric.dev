use cgp::prelude::*;

use std::borrow::Cow;

#[cgp_auto_dispatch]
pub trait HasName {
    fn name(&self) -> Cow<str>;
}

fn main() {}
