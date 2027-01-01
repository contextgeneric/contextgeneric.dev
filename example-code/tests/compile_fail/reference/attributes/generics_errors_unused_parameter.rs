use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
#[generics(Label)]
pub mod codes {
    use super::HasCurrencyType;

    pub struct Code {
        pub currency: Currency,
    }
}

fn main() {}
