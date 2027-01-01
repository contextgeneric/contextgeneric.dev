//! `docs/reference/fields/implicit.md`, *Errors*: the bound stands on the impl, which does not
//! have the parameter.

use cgp::prelude::*;

#[cgp_component(Reader)]
pub trait CanRead {
    fn read<T>(&self);
}

#[cgp_impl(new ReadValue)]
impl Reader {
    fn read<T>(&self, #[implicit] value: &T) {
        let _ = value;
    }
}

fn main() {}
