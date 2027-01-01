//! `docs/reference/fields/use_field_ref.md`, *Forms*: a table takes the alias `WithFieldRef`.

use cgp::prelude::*;

use cgp::core::field::impls::UseFieldRef;

pub struct Config;

pub struct StoredConfig(pub Config);

impl AsRef<Config> for StoredConfig {
    fn as_ref(&self) -> &Config {
        &self.0
    }
}

#[cgp_getter]
pub trait HasConfig {
    fn config(&self) -> &Config;
}

#[derive(HasField)]
pub struct App {
    pub config: StoredConfig,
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
