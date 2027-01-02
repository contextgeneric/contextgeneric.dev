//! `docs/reference/extensible-data/maps/transform_map.md`, *Errors*: the port is set.

use cgp::prelude::*;

use cgp::core::field::impls::{IsNothing, IsPresent};
use cgp::core::field::traits::TransformMap;
use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder, TransformMapFields};

pub trait Fallback {
    fn fallback() -> Self;
}

pub struct FillFallback;

impl<T: Fallback> TransformMap<IsNothing, IsPresent, T> for FillFallback {
    fn transform_mapped(_value: ()) -> T {
        T::fallback()
    }
}

#[derive(CgpData)]
pub struct Server {
    pub host: String,
    pub port: u16,
}

impl Fallback for String {
    fn fallback() -> Self {
        "localhost".to_owned()
    }
}

impl Fallback for u16 {
    fn fallback() -> Self {
        8080
    }
}

pub fn local(port: u16) -> Server {
    let partial = Server::builder().build_field(PhantomData::<Symbol!("port")>, port);

    TransformMapFields::<FillFallback, IsPresent>::transform_map_fields(partial).finalize_build()
}

fn main() {}
