//! Code from `docs/reference/attributes/generics.md` — `#[generics]`.

pub mod example {
    use cgp::prelude::*;

    use crate::reference::macros::cgp_module::example::{App, HasCurrencyType};

    #[cgp_module]
    #[use_type(HasCurrencyType.Currency)]
    #[generics(Tag: PartialEq)]
    pub mod payments {
        use super::HasCurrencyType;

        pub struct Payment {
            pub currency: Currency,
            pub tag: Tag,
        }

        pub fn payment(currency: Currency, tag: Tag) -> Payment {
            Payment { currency, tag }
        }

        pub fn same_tag(first: &Payment, second: &Payment) -> bool {
            first.tag == second.tag
        }
    }

    pub fn main() {
        let first: Payment<App, u8> = App::payment("EUR".to_owned(), 1);
        let second = App::payment("USD".to_owned(), 1);

        assert!(App::same_tag(&first, &second));
    }

    #[test]
    fn the_functions_share_the_parameter() {
        main();
    }
}

pub mod types_of_the_module {
    use cgp::prelude::*;

    use crate::reference::macros::cgp_module::example::{App, HasCurrencyType};

    #[cgp_module]
    #[use_type(HasCurrencyType.Currency)]
    #[generics('a, Label, const DIGITS: usize = 3)]
    #[uses(HasCurrencyType<Currency: 'a>)]
    pub mod codes {
        use core::marker::PhantomData;

        use super::HasCurrencyType;

        pub struct Code {
            pub currency: &'a Currency,
            pub digits: [u8; DIGITS],
            pub unused: PhantomData<(Self, Label)>,
        }

        pub fn new_code(currency: &'a Currency, digits: [u8; DIGITS]) -> Code {
            Code { currency, digits, unused: PhantomData }
        }
    }

    #[test]
    fn a_type_takes_every_parameter() {
        let currency = "EUR".to_owned();
        let code: Code<'_, App, u8, 3> =
            <App as Codes<'_, u8, 3>>::new_code(&currency, [9, 7, 8]);
        assert_eq!((code.currency.as_str(), code.digits), ("EUR", [9, 7, 8]));
    }
}
