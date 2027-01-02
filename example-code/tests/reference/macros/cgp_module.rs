//! Code from `docs/reference/macros/cgp_module.md` — `#[cgp_module]`.

pub mod example {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasCurrencyType {
        type Currency;
    }

    #[cgp_type]
    pub trait HasQuantityType {
        type Quantity: PartialOrd;
    }

    #[cgp_module]
    #[use_type(HasCurrencyType.Currency, HasQuantityType.Quantity)]
    pub mod transfers {
        use super::{HasCurrencyType, HasQuantityType};

        #[derive(Debug, PartialEq)]
        pub struct Amount {
            pub currency: Currency,
            pub quantity: Quantity,
        }

        pub fn new_amount(currency: Currency, quantity: Quantity) -> Amount {
            Amount { currency, quantity }
        }

        pub fn within_limit(&self, #[implicit] max_quantity: &Quantity, amount: &Amount) -> bool {
            amount.quantity <= *max_quantity
        }
    }

    #[derive(HasField)]
    pub struct App {
        pub max_quantity: u64,
    }

    delegate_components! {
        App {
            type currency_type_provider::Currency = String;
            type quantity_type_provider::Quantity = u64;
        }
    }

    pub fn main() {
        let app = App { max_quantity: 10 };
        let amount = App::new_amount("EUR".to_owned(), 5);

        assert!(app.within_limit(&amount));
    }

    #[test]
    fn the_application_has_the_functions() {
        main();
    }
}

pub mod the_type_outside_the_module {
    use cgp::prelude::*;

    use super::example::*;

    #[derive(HasField)]
    pub struct Account {
        pub balance: Amount<App>,
    }

    #[cgp_fn]
    #[use_type(Transfers.Amount)]
    pub fn count_allowed(&self, amounts: Vec<Amount>) -> usize {
        amounts.iter().filter(|amount| self.within_limit(amount)).count()
    }

    #[cgp_fn]
    #[use_type(HasQuantityType.Quantity, Transfers.{open Amount})]
    pub fn into_quantity(&self, amount: Amount) -> Quantity {
        amount.quantity
    }

    #[test]
    fn both_imports_work() {
        let app = App { max_quantity: 10 };
        let amounts = vec![
            App::new_amount("EUR".to_owned(), 5),
            App::new_amount("EUR".to_owned(), 50),
        ];
        assert_eq!(app.count_allowed(amounts), 1);

        let account = Account { balance: App::new_amount("EUR".to_owned(), 7) };
        assert_eq!(app.into_quantity(account.balance), 7);
    }
}

pub mod an_impl_by_hand {
    use core::fmt::{self, Display};

    use cgp::prelude::*;

    use super::example::{HasCurrencyType, currency_type_provider};

    #[cgp_module]
    #[use_type(HasCurrencyType.Currency)]
    pub mod prices {
        use super::HasCurrencyType;

        pub struct Price {
            pub currency: Currency,
            pub cents: u64,
        }
    }

    impl<Currency: Display> Display for prices_types::Price<Currency> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "{} cents {}", self.cents, self.currency)
        }
    }

    pub struct Shop;

    delegate_components! {
        Shop {
            type currency_type_provider::Currency = String;
        }
    }

    #[test]
    fn the_alias_prints() {
        let price = Price::<Shop> { currency: "EUR".to_owned(), cents: 5 };
        assert_eq!(price.to_string(), "5 cents EUR");
    }
}

pub mod a_name_in_a_macro {
    use cgp::prelude::*;

    use super::example::{App, HasCurrencyType};

    #[cgp_module]
    #[use_type(HasCurrencyType.Currency)]
    pub mod outcomes {
        use super::HasCurrencyType;

        pub enum Outcome {
            Done,
            Held(Currency),
        }

        pub struct Fee(pub Currency);

        pub type Items = Vec<Currency>;

        pub fn is_held(outcome: &Outcome) -> bool {
            matches!(outcome, Outcome::<Self>::Held(_))
        }

        pub fn fees(currency: Currency) -> Vec<Fee> {
            vec![outcomes_types::Fee(currency)]
        }

        pub fn no_items() -> Items {
            Items::<Self>::new()
        }

        pub fn is_done(outcome: &Outcome) -> bool {
            use outcomes_types::Outcome::*;

            match outcome {
                Done => true,
                Held(_) => false,
            }
        }
    }

    #[test]
    fn each_form_compiles() {
        let held: Outcome<App> = Outcome::<App>::Held("EUR".to_owned());
        assert!(App::is_held(&held));
        assert!(!App::is_done(&held));
        assert!(App::is_done(&Outcome::<App>::Done));
        assert_eq!(App::fees("EUR".to_owned()).len(), 1);
        assert!(App::no_items().is_empty());
    }
}

/// The expansion in the page's simplified form.
pub mod expansion {
    use cgp::prelude::*;

    use super::example::{HasCurrencyType, currency_type_provider};

    #[cgp_module]
    #[use_type(HasCurrencyType.Currency)]
    pub mod prices {
        use super::HasCurrencyType;

        pub struct Price {
            pub currency: Currency,
            pub cents: u64,
        }

        pub fn free(currency: Currency) -> Price {
            Price { currency, cents: 0 }
        }
    }

    pub mod generated {
        use super::HasCurrencyType;

        mod prices {
            use super::HasCurrencyType;

            #[doc(hidden)]
            pub mod prices_types {
                #[allow(unused_imports)]
                use super::*;

                pub struct Price<Currency> {
                    pub currency: Currency,
                    pub cents: u64,
                }
            }

            pub type Price<Context> = prices_types::Price<<Context as HasCurrencyType>::Currency>;

            pub trait Prices: HasCurrencyType {
                type Price;

                fn free(currency: <Self as HasCurrencyType>::Currency) -> Self::Price;
            }

            impl<__Context__> Prices for __Context__
            where
                Self: HasCurrencyType,
            {
                type Price = Price<Self>;

                fn free(currency: <Self as HasCurrencyType>::Currency) -> Self::Price {
                    prices_types::Price { currency, cents: 0 }
                }
            }
        }

        pub use prices::*;
    }

    pub struct Shop;

    delegate_components! {
        Shop {
            type currency_type_provider::Currency = String;
        }
    }

    #[test]
    fn the_listing_behaves_as_the_macro() {
        let real = <Shop as Prices>::free("EUR".to_owned());
        let shown = <Shop as generated::Prices>::free("EUR".to_owned());
        assert_eq!((real.currency, real.cents), (shown.currency, shown.cents));
    }
}
