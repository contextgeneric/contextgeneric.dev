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

pub struct Shop;

impl HasCurrencyType for Shop {
    type Currency = String;
}

fn main() {
    let _price: Price<Shop> = Price { currency: "EUR".to_owned(), cents: 5 };
}
