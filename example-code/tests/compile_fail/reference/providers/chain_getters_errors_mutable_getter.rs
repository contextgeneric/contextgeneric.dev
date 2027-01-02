//! `docs/reference/fields/chain_getters.md`, *Errors*: a chain cannot write. This is an open
//! bug.

use cgp::prelude::*;

use cgp::core::component::WithProvider;
use cgp::core::field::impls::{ChainGetters, UseField};

#[cgp_getter]
pub trait HasPort {
    fn port(&mut self) -> &mut u16;
}

#[derive(HasField)]
pub struct Config {
    pub port: u16,
}

#[derive(HasField)]
pub struct App {
    pub config: Config,
}

type ConfigPort = ChainGetters<Product![UseField<Symbol!("config")>, UseField<Symbol!("port")>]>;

delegate_components! {
    App {
        PortGetterComponent: WithProvider<ConfigPort>,
    }
}

check_components! {
    App {
        PortGetterComponent,
    }
}

fn main() {}
