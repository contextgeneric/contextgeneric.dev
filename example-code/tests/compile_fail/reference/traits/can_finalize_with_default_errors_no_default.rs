//! `docs/reference/extensible-data/optional-fields/can_finalize_with_default.md`, *Errors*: a
//! `Port` has no default.

use cgp::prelude::*;

use cgp::core::field::traits::{BuildField, HasBuilder};
use cgp::extra::field::impls::CanFinalizeWithDefault;

pub struct Port(pub u16);

#[derive(CgpData)]
pub struct Server {
    pub host: String,
    pub port: Port,
}

pub fn server(host: String) -> Server {
    Server::builder()
        .build_field(PhantomData::<Symbol!("host")>, host)
        .finalize_with_default()
}

fn main() {}
