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
}

#[cgp_fn]
#[use_type(Prices.Price)]
pub fn cents(&self, price: &Price) -> u64 {
    price.cents
}

fn main() {}
