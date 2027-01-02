//! `docs/reference/fields/cgp_auto_getter.md`, ## Errors: a returned `&'static str` is a borrow of the
//! field, which does not live long enough.

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasLabel {
    fn label(&self) -> &'static str;
}

fn main() {}
