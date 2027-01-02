//! `docs/reference/extensible-data/casts/can_upcast.md`, *Errors*: `Letters` has no `Quit`.

use cgp::prelude::*;

use cgp::core::field::impls::CanUpcast;

#[derive(CgpData)]
pub enum KeyboardEvent {
    Key(char),
    Quit,
}

#[derive(CgpData)]
pub enum Letters {
    Key(char),
}

pub fn widen(event: KeyboardEvent) -> Letters {
    event.upcast(PhantomData::<Letters>)
}

fn main() {}
