//! Code from `docs/reference/abstract-types/use_type_open.md` — *`#[use_type]` with `open`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/attributes/`.

/// The example at the top of the page, and the function of ## Expansion, compared with `cargo cgp
/// expand`.
pub mod example_and_expansion {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasCurrencyType {
        type Currency;
    }

    #[cgp_module]
    #[use_type(HasCurrencyType.Currency)]
    pub mod transfers {
        use super::HasCurrencyType;

        pub struct Amount {
            pub currency: Currency,
            pub cents: u64,
        }

        pub enum Outcome {
            Held { amount: Amount },
            Done(Amount),
        }

        pub struct Pair(pub Amount, pub Amount);
    }

    #[cgp_fn]
    #[use_type(HasCurrencyType.Currency, Transfers.{open Amount})]
    pub fn one_cent(&self, currency: Currency) -> Amount {
        Amount { currency, cents: 1 }
    }

    #[cgp_fn]
    #[use_type(Transfers.{open Amount, open Outcome, open Pair})]
    pub fn settle(&self, outcome: Outcome, pair: Pair) -> (Amount, Pair) {
        let Pair(first, second) = pair;

        match outcome {
            Outcome::Held { amount: Amount { currency, cents } } => {
                (Amount { currency, cents }, Pair(second, first))
            }
            Outcome::Done(amount) => (amount, Pair(first, second)),
        }
    }

    pub struct App;

    delegate_components! {
        App {
            type currency_type_provider::Currency = String;
        }
    }

    #[test]
    fn the_types_are_open() {
        let amount = |cents| Amount::<App> { currency: "EUR".to_owned(), cents };
        assert_eq!(App.one_cent("EUR".to_owned()).cents, 1);

        let (held, pair) =
            App.settle(Outcome::<App>::Held { amount: amount(5) }, Pair::<App> { 0: amount(1), 1: amount(2) });
        assert_eq!((held.cents, pair.0.cents, pair.1.cents), (5, 2, 1));

        let (done, pair) =
            App.settle(Outcome::<App>::Done(amount(6)), Pair::<App> { 0: amount(1), 1: amount(2) });
        assert_eq!((done.cents, pair.0.cents), (6, 1));
    }
}

/// ## Forms: a rename, another context, and a path to the trait. ## Errors: the forms to write in a
/// macro and in a pattern.
pub mod forms {
    use cgp::prelude::*;

    pub mod ledger {
        use cgp::prelude::*;

        #[cgp_type]
        pub trait HasCurrencyType {
            type Currency;
        }

        #[cgp_module]
        #[use_type(HasCurrencyType.Currency)]
        pub mod transfers {
            use super::HasCurrencyType;

            pub struct Amount {
                pub currency: Currency,
                pub cents: u64,
            }

            pub enum Outcome {
                Held { amount: Amount },
                Done(Amount),
            }

            pub struct Pair(pub Amount, pub Amount);
        }
    }

    use ledger::{Amount, Outcome, Pair, Transfers};

    #[cgp_fn]
    #[use_type(Transfers.{open Amount as Money})]
    pub fn cents(&self, money: Money) -> u64 {
        let Money { cents, .. } = money;
        cents
    }

    #[cgp_fn]
    #[use_type(Transfers.{open Amount} in Bank)]
    pub fn cents_of<Bank>(&self, amount: Amount) -> u64 {
        amount.cents
    }

    #[cgp_fn]
    #[use_type(Transfers.{open Outcome, open Pair})]
    pub fn in_a_macro(&self, outcome: Outcome, pair: Pair) -> bool {
        let Pair(_, _second) = pair;
        matches!(outcome, Outcome::<Self>::Done(_))
    }

    pub mod by_path {
        use cgp::prelude::*;

        use super::ledger;

        #[cgp_fn]
        #[use_type(ledger::Transfers.{open Amount})]
        pub fn cents_by_path(&self, amount: Amount) -> u64 {
            amount.cents
        }
    }
}

/// ## Forms: a module with a lifetime, whose type borrows an abstract type.
pub mod a_module_with_a_lifetime {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasCurrencyType {
        type Currency;
    }

    #[cgp_module]
    #[generics('a, T)]
    #[use_type(HasCurrencyType.Currency)]
    #[uses(HasCurrencyType<Currency: 'a>)]
    pub mod tags {
        use core::marker::PhantomData;

        use super::HasCurrencyType;

        pub struct Tag {
            pub currency: &'a Currency,
            pub tag: T,
            pub context: PhantomData<Self>,
        }
    }

    #[cgp_fn]
    #[use_type(HasCurrencyType.Currency, Tags<'a, u8>.{open Tag})]
    #[uses(HasCurrencyType<Currency: 'a>)]
    pub fn read_tag<'a>(&self, currency: &'a Currency) -> u8 {
        let Tag { tag, .. } = Tag { currency, tag: 7, context: PhantomData };
        tag
    }

    pub struct App;

    delegate_components! {
        App {
            type currency_type_provider::Currency = String;
        }
    }

    #[test]
    fn the_tag_is_read() {
        assert_eq!(App.read_tag(&"EUR".to_owned()), 7);
    }
}

/// ## Forms: a module with parameters, and a default.
pub mod a_module_with_parameters {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasCurrencyType {
        type Currency;
    }

    #[cgp_module]
    #[generics(T = u8)]
    #[use_type(HasCurrencyType.Currency)]
    pub mod tags {
        use core::marker::PhantomData;

        use super::HasCurrencyType;

        pub struct Tag {
            pub currency: Currency,
            pub tag: T,
            pub context: PhantomData<Self>,
        }

        pub struct Tagged<V> {
            pub currency: Currency,
            pub tag: T,
            pub value: V,
            pub context: PhantomData<Self>,
        }
    }

    #[cgp_fn]
    #[use_type(Tags<u8>.{open Tag})]
    pub fn tag_of(&self, tag: Tag) -> u8 {
        tag.tag
    }

    #[cgp_fn]
    #[use_type(Tags.{open Tag})]
    pub fn default_tag_of(&self, tag: Tag) -> u8 {
        tag.tag
    }

    #[cgp_fn]
    #[use_type(Tags<u8>.{open Tagged<V>})]
    pub fn value_of<V>(&self, tagged: Tagged) -> V {
        tagged.value
    }
}
