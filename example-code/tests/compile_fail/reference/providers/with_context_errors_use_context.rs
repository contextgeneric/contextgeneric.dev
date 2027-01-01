//! `docs/reference/wiring/with_context.md`, *Forms*: `UseContext` in place of the alias asks
//! for the same trait again.

use cgp::prelude::*;

use cgp::core::component::UseContext;

#[cgp_type]
pub trait HasNameType {
    type Name;
}

pub struct App;

delegate_components! {
    App {
        NameTypeProviderComponent: UseContext,
    }
}

check_components! {
    App {
        NameTypeProviderComponent,
    }
}

fn main() {}
