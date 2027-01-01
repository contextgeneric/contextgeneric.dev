use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
#[generics('a)]
pub mod codes {
    use super::HasCurrencyType;

    pub struct Code {
        pub currency: &'a Currency,
    }
}

fn main() {}
