//! `docs/reference/abstract-types/use_type_open.md`, *Errors*: an argument takes no attribute.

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
#[use_type(Transfers.{open Amount, open Pair})]
pub fn run(&self, first: Amount, second: Amount) -> Pair {
    Pair(first, #[allow(unused)] second)
}

fn main() {}
