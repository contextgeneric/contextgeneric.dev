//! `docs/reference/abstract-types/use_type_open.md`, *Forms*: the function repeats the lifetime
//! bound of the module.

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[generics('a, T)]
#[use_type(HasCurrencyType.Currency)]
#[uses(HasCurrencyType<Currency: 'a>)]
pub mod tags {
    use core::marker::PhantomData;

    use super::HasCurrencyType;

    pub struct Tag {
        pub currency: &'a Currency,
        pub tag: T,
        pub context: PhantomData<Self>,
    }
}

#[cgp_fn]
#[use_type(Tags<'a, u8>.{open Tag})]
pub fn run<'a>(&self, tag: Tag) -> u8 {
    tag.tag
}

fn main() {}
