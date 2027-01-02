//! `docs/reference/wiring/with_field_ref.md`, *the example*: `UseField` needs a field of the
//! type that the getter returns.

use cgp::prelude::*;

use cgp::core::field::impls::UseField;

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
        ConfigGetterComponent: UseField<Symbol!("config")>,
    }
}

check_components! {
    App {
        ConfigGetterComponent,
    }
}

fn main() {}
