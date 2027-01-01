//! `docs/reference/abstract-types/use_type_open.md`, *Forms*: a type without an abstract type
//! cannot be opened.

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod transfers {
    use super::HasCurrencyType;

    pub struct Amount {
        pub currency: Currency,
        pub cents: u64,
    }

    pub enum Outcome {
        Held { amount: Amount },
        Done(Amount),
    }

    pub struct Pair(pub Amount, pub Amount);

    pub struct Count {
        pub count: u64,
    }
}

#[cgp_fn]
#[use_type(Transfers.{open Count})]
pub fn run(&self, count: Count) -> u64 {
    count.count
}

fn main() {}
