use std::borrow::Cow;

use cgp::prelude::*;

#[cgp_component(NameReader)]
#[derive_dyn]
pub trait CanReadName {
    fn name(&self) -> Cow<str>;
}

fn main() {}
