//! `docs/reference/wiring/with_delegated_type.md`, *Forms*: the table lacks a type.

use cgp::prelude::*;

use cgp::core::types::WithDelegatedType;

#[cgp_type]
pub trait HasIndexType {
    type Index;
}

delegate_components! {
    new AppTypes {}
}

pub struct App;

delegate_components! {
    App {
        IndexTypeProviderComponent: WithDelegatedType<AppTypes>,
    }
}

check_components! {
    App {
        IndexTypeProviderComponent,
    }
}

fn main() {}
