use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod wallets {
    use super::HasCurrencyType;

    #[bounds(Clone)]
    #[derive(Clone)]
    pub struct Wallet {
        pub currency: Currency,
    }

    pub fn new_wallet(currency: Currency) -> Wallet {
        Wallet { currency }
    }
}

pub struct Token;

pub struct App;

impl HasCurrencyType for App {
    type Currency = Token;
}

fn main() {
    let _ = App::new_wallet(Token);
}
