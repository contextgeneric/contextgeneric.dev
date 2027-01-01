//! Code from `docs/concepts/cgp-modules.md` — *CGP modules*.

/// The form without a module, at the top of the page.
pub mod without_a_module {
    use cgp::prelude::*;

    use core::fmt::Display;

    #[cgp_type]
    pub trait HasCurrencyType {
        type Currency: Display;
    }

    #[cgp_type]
    pub trait HasQuantityType {
        type Quantity: PartialOrd + Display;
    }

    pub struct Amount<Currency, Quantity> {
        pub currency: Currency,
        pub quantity: Quantity,
    }

    #[cgp_fn]
    #[use_type(HasCurrencyType.Currency, HasQuantityType.Quantity)]
    pub fn new_amount(currency: Currency, quantity: Quantity) -> Amount<Currency, Quantity> {
        Amount { currency, quantity }
    }

    #[cgp_fn]
    #[use_type(HasCurrencyType.Currency, HasQuantityType.Quantity)]
    pub fn within_limit(
        &self,
        #[implicit] max_quantity: &Quantity,
        amount: &Amount<Currency, Quantity>,
    ) -> bool {
        amount.quantity <= *max_quantity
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

    #[test]
    fn the_functions_use_the_types_of_the_context() {
        let amount = App::new_amount("EUR".to_owned(), 5);

        assert!(App { max_quantity: 10 }.within_limit(&amount));
    }
}

/// ## One import for all functions, and the sections after it
pub mod one_import_for_all_functions {
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    use core::fmt::Display;

    #[cgp_type]
    pub trait HasCurrencyType {
        type Currency: Display;
    }

    #[cgp_type]
    pub trait HasQuantityType {
        type Quantity: PartialOrd + Display;
    }

    #[cgp_module]
    #[use_type(HasCurrencyType.Currency, HasQuantityType.Quantity)]
    #[handle_error]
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

        pub fn check_amount(&self, amount: Amount) -> Result<Amount, Error> {
            if !self.within_limit(&amount) {
                return Err(raise_error!(
                    "{} {} is above the limit",
                    amount.quantity,
                    amount.currency
                ));
            }

            Ok(amount)
        }
    }

    #[derive(HasField)]
    pub struct App {
        pub max_quantity: u64,
    }

    delegate_components! {
        App {
            namespace DefaultNamespace;
            type currency_type_provider::Currency = String;
            type quantity_type_provider::Quantity = u64;

            @cgp.core.error: UseAnyhowError,
        }
    }

    pub fn check_transfer(app: &App, quantity: u64) -> Result<Amount<App>, anyhow::Error> {
        app.check_amount(App::new_amount("EUR".to_owned(), quantity))
    }

    pub struct Account {
        pub balance: Amount<App>,
    }

    #[cgp_fn]
    #[use_type(HasErrorType.Error, Transfers.Amount)]
    pub fn check_all(&self, amounts: Vec<Amount>) -> Result<Vec<Amount>, Error> {
        amounts
            .into_iter()
            .map(|amount| self.check_amount(amount))
            .collect()
    }

    #[cgp_fn]
    #[use_type(Transfers.{open Amount})]
    pub fn describe(&self, amount: &Amount) -> String {
        let Amount { currency, quantity } = amount;

        format!("{quantity} {currency}")
    }

    // The test that *The limits of a module* describes.
    fn check<Context: Transfers>() {}

    #[test]
    fn an_application_has_the_functions() {
        check::<App>();

        let app = App { max_quantity: 10 };
        assert_eq!(
            check_transfer(&app, 11).unwrap_err().to_string(),
            "11 EUR is above the limit"
        );

        let amounts = app
            .check_all(vec![App::new_amount("EUR".to_owned(), 5)])
            .unwrap();
        assert_eq!(app.describe(&amounts[0]), "5 EUR");
        assert_eq!(
            format!("{:?}", amounts[0]),
            "Amount { currency: \"EUR\", quantity: 5 }"
        );
    }
}
