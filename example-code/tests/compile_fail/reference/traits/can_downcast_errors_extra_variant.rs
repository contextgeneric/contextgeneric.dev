//! `docs/reference/extensible-data/casts/can_downcast.md`, *Errors*: an event is never a
//! `Touch`.

use cgp::prelude::*;

use cgp::core::field::impls::CanDowncast;

#[derive(CgpData)]
pub enum Event {
    Key(char),
    Quit,
    Click(u16),
}

#[derive(CgpData)]
pub enum PointerEvent {
    Click(u16),
    Touch,
}

pub fn pointer(event: Event) -> Option<PointerEvent> {
    event.downcast(PhantomData::<PointerEvent>).ok()
}

fn main() {}
