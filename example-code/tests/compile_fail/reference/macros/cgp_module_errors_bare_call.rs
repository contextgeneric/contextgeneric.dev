use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod prices {
    use super::HasCurrencyType;

    pub struct Price {
        pub currency: Currency,
        pub cents: u64,
    }

    pub fn new_price(currency: Currency, cents: u64) -> Price {
        Price { currency, cents }
    }

    pub fn free(currency: Currency) -> Price {
        new_price(currency, 0)
    }
}

fn main() {}
