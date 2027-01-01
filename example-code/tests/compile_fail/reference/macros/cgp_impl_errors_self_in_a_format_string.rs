//! `docs/reference/components/cgp_impl.md`, *Errors*: the macro does not look into strings.

use cgp::prelude::*;

use std::fmt::Display;

#[cgp_component(Labeler)]
pub trait CanLabel {
    fn label(&self) -> String;
}

#[cgp_impl(new LabelByDisplay)]
#[uses(Display)]
impl Labeler {
    fn label(&self) -> String {
        format!("{self}")
    }
}

fn main() {}
