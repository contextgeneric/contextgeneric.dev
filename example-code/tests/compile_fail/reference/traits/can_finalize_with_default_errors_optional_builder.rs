//! `docs/reference/extensible-data/optional-fields/can_finalize_with_default.md`, *Errors*: the
//! field is set, and its type does not say so.

use cgp::prelude::*;

use cgp::extra::field::impls::{CanFinalizeWithDefault, HasOptionalBuilder, SetOptional};

pub struct Port(pub u16);

#[derive(CgpData)]
pub struct Server {
    pub host: String,
    pub port: Port,
}

pub fn server(host: String, port: Port) -> Server {
    Server::optional_builder()
        .set(PhantomData::<Symbol!("host")>, host)
        .set(PhantomData::<Symbol!("port")>, port)
        .finalize_with_default()
}

fn main() {}
