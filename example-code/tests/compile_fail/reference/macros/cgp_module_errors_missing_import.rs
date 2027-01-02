use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod prices {
    pub struct Price {
        pub currency: Currency,
        pub cents: u64,
    }
}

fn main() {}
