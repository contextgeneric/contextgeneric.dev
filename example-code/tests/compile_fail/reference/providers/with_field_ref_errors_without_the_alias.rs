//! `docs/reference/wiring/with_field_ref.md`, *Forms*: `UseFieldRef` alone is no provider of a
//! getter.

use cgp::prelude::*;

use cgp::core::field::impls::UseFieldRef;

pub struct Config {
    pub port: u16,
}

#[cgp_getter]
pub trait HasConfig {
    fn config(&self) -> &Config;
}

#[derive(HasField)]
pub struct App {
    pub config: Box<Config>,
}

delegate_components! {
    App {
        ConfigGetterComponent: UseFieldRef<Symbol!("config"), Config>,
    }
}

check_components! {
    App {
        ConfigGetterComponent,
    }
}

fn main() {}
