//! `docs/reference/abstract-types/use_type_open.md`, *Errors*: a plain import does not open the
//! struct.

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
#[use_type(HasCurrencyType.Currency, Transfers.Amount)]
pub fn run(&self, currency: Currency) -> Amount {
    Amount { currency, cents: 1 }
}

fn main() {}
