use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[generics(T)]
#[use_type(HasCurrencyType.Currency)]
pub mod tags {
    use super::HasCurrencyType;

    pub struct Tag {
        pub currency: Currency,
    }
}

fn main() {}
