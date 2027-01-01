use cgp::prelude::*;

#[cgp_type]
pub trait HasQuantityType {
    type Quantity;
}

#[cgp_module]
#[use_type(HasQuantityType.Quantity)]
pub mod amounts {
    use super::HasQuantityType;

    pub struct Amount {
        pub quantity: Quantity,
    }

    pub fn new_amount(quantity: Quantity) -> Amount {
        Amount { quantity }
    }
}

#[cgp_fn]
#[use_type(Amounts.Amount, HasQuantityType.Quantity)]
pub fn make_amount(&self, quantity: Quantity) -> Amount {
    Amount { quantity }
}

fn main() {}
