//! Code from `docs/reference/attributes/bounds.md` — `#[bounds]`.

pub mod example {
    use cgp::prelude::*;

    use crate::reference::macros::cgp_module::example::{App, HasCurrencyType};

    #[cgp_module]
    #[use_type(HasCurrencyType.Currency)]
    pub mod wallets {
        use super::HasCurrencyType;

        #[bounds(Clone)]
        #[derive(Clone)]
        pub struct Wallet {
            pub currency: Currency,
            pub cents: u64,
        }

        pub fn new_wallet(currency: Currency, cents: u64) -> Wallet {
            Wallet { currency, cents }
        }
    }

    #[cgp_fn]
    #[use_type(HasCurrencyType.Currency, Wallets.Wallet)]
    pub fn twin_wallets(&self, currency: Currency, cents: u64) -> (Wallet, Wallet) {
        let wallet = Self::new_wallet(currency, cents);
        (wallet.clone(), wallet)
    }

    #[test]
    fn the_imported_type_is_cloned() {
        let (first, second) = App { max_quantity: 1 }.twin_wallets("EUR".to_owned(), 5);
        assert_eq!(first.cents, second.cents);
    }
}
