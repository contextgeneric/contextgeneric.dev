//! `docs/reference/abstract-types/use_type_open.md`, *Forms*: the type is imported beside the
//! trait.

use cgp::prelude::*;

pub mod ledger {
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
}

use ledger::Transfers;

#[cgp_fn]
#[use_type(Transfers.{open Amount})]
pub fn run(&self, amount: Amount) -> u64 {
    amount.cents
}

fn main() {}
