//! `docs/reference/extensible-data/casts/can_downcast_fields.md`, *Errors*: the first target
//! had the `Key` already.

use cgp::prelude::*;

use cgp::core::field::impls::{CanDowncast, CanDowncastFields};

#[derive(CgpData)]
pub enum Event {
    Key(char),
    Quit,
    Click(u16),
}

#[derive(CgpData)]
pub enum KeyboardEvent {
    Key(char),
    Quit,
}

#[derive(CgpData)]
pub enum Input {
    Key(char),
    Click(u16),
}

pub fn input(event: Event) -> Option<Input> {
    let rest = event.downcast(PhantomData::<KeyboardEvent>).err()?;

    rest.downcast_fields(PhantomData::<Input>).ok()
}

fn main() {}
