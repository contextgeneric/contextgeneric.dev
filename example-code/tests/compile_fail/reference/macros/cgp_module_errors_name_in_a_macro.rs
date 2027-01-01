use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod outcomes {
    use super::HasCurrencyType;

    pub enum Outcome {
        Done,
        Held(Currency),
    }

    pub fn is_held(outcome: &Outcome) -> bool {
        matches!(outcome, Outcome::Held(_))
    }
}

fn main() {}
