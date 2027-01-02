//! `docs/reference/abstract-types/index.md`, *Types that several contexts share*: a context
//! cannot replace one type of the table.

use cgp::prelude::*;

#[cgp_type]
#[prefix(@app.types in DefaultNamespace)]
pub trait HasQuantityType {
    type Quantity;
}

delegate_components! {
    new AppTypes {
        type quantity_type_provider::Quantity = u64;
    }
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        type @app.types.quantity_type_provider::Quantity = u32;

        @app.types: AppTypes,
    }
}

fn main() {}
