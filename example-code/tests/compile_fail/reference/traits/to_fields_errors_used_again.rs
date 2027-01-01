//! `docs/reference/extensible-data/shapes/to_fields.md`, *Forms*: `to_fields` takes the value.

use cgp::prelude::*;

use cgp::core::field::traits::ToFields;
use cgp::core::field::types::{Cons, Nil};
#[derive(HasFields)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

pub fn into_parts(config: Config) -> (String, u16) {
    let Cons(host, Cons(port, Nil)) = config.to_fields();

    (host.value, port.value + config.port)
}

fn main() {}
