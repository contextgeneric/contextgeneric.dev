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

pub struct App;

delegate_components! {
    App {
        type quantity_type_provider::Quantity = u64;
    }
}

pub fn double(amount: &Amount<App>) -> Amount<App> {
    Amount {
        quantity: amount.quantity * 2,
    }
}

fn main() {}
