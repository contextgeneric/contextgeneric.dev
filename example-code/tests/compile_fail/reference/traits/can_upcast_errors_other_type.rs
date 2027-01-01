//! `docs/reference/extensible-data/casts/can_upcast.md`, *Errors*: `Bytes` has another type for
//! `Key`.

use cgp::prelude::*;

use cgp::core::field::impls::CanUpcast;

#[derive(CgpData)]
pub enum KeyboardEvent {
    Key(char),
    Quit,
}

#[derive(CgpData)]
pub enum Bytes {
    Key(u8),
    Quit,
}

pub fn widen(event: KeyboardEvent) -> Bytes {
    event.upcast(PhantomData::<Bytes>)
}

fn main() {}
