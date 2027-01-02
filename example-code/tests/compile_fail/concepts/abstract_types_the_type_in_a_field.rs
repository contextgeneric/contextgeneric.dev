//! *Abstract types*, under *The type in a field of the context*: the type stands alone in the
//! last field.

use cgp::prelude::*;

#[cgp_type]
#[prefix(@app.types in DefaultNamespace)]
pub trait HasUserIdType {
    type UserId;
}

#[cgp_type]
#[prefix(@app.types in DefaultNamespace)]
pub trait HasQuantityType {
    type Quantity;
}

delegate_components! {
    new AppTypes {
        type user_id_type_provider::UserId = String;
        type quantity_type_provider::Quantity = u64;
    }
}

pub struct WebApp;

delegate_components! {
    WebApp {
        namespace DefaultNamespace;

        @app.types: AppTypes,
    }
}

#[derive(HasField)]
pub struct Warehouse {
    pub name: String,
    pub stock: <Warehouse as HasQuantityType>::Quantity,
}

delegate_components! {
    Warehouse {
        namespace DefaultNamespace;

        @app.types: AppTypes,
    }
}

fn main() {}
