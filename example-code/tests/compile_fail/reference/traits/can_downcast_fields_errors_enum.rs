//! `docs/reference/extensible-data/casts/can_downcast_fields.md`, *Errors*: an enum is no
//! extractor.

use cgp::prelude::*;

use cgp::core::field::impls::CanDowncastFields;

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

pub fn keyboard(event: Event) -> bool {
    event.downcast_fields(PhantomData::<KeyboardEvent>).is_ok()
}

fn main() {}
