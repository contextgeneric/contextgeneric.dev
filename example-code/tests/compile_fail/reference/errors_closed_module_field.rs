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
pub fn quantity_of(&self, amount: Amount) -> Quantity {
    amount.quantity
}

fn main() {}
