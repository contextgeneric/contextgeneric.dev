//! `docs/reference/wiring/with_provider.md`, *Forms*: a getter with several methods has no such
//! impl.

use cgp::prelude::*;

use cgp::core::field::impls::WithField;

#[cgp_getter]
pub trait HasNames {
    fn first_name(&self) -> &str;
    fn last_name(&self) -> &str;
}

#[derive(HasField)]
pub struct App {
    pub first_name: String,
    pub last_name: String,
}

delegate_components! {
    App {
        NamesGetterComponent: WithField<Symbol!("first_name")>,
    }
}

check_components! {
    App {
        NamesGetterComponent,
    }
}

fn main() {}
