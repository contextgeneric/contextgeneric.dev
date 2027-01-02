//! `docs/reference/abstract-types/use_type_open.md`, *Forms*: a type with a parameter of its
//! own needs the arguments of the module.

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[generics(T = u8)]
#[use_type(HasCurrencyType.Currency)]
pub mod tags {
    use core::marker::PhantomData;

    use super::HasCurrencyType;

    pub struct Tagged<V> {
        pub currency: Currency,
        pub tag: T,
        pub value: V,
        pub context: PhantomData<Self>,
    }
}

#[cgp_fn]
#[use_type(Tags.{open Tagged<V>})]
pub fn run<V>(&self, tagged: Tagged) -> V {
    tagged.value
}

fn main() {}
