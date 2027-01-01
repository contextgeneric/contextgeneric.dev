//! `docs/reference/extensible-data/optional-fields/can_build_with_default.md`, *Errors*: a
//! `Port` has no default.

use cgp::prelude::*;

use cgp::extra::field::impls::CanBuildWithDefault;

pub struct Port(pub u16);

#[derive(CgpData)]
pub struct Server {
    pub host: String,
    pub port: Port,
}

#[derive(CgpData)]
pub struct Host {
    pub host: String,
}

pub fn server(host: Host) -> Server {
    Server::build_with_default(host)
}

fn main() {}
