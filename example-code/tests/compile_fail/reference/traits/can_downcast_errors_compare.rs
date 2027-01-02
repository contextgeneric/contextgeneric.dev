//! `docs/reference/extensible-data/casts/can_downcast.md`, *Errors*: the rest has no
//! `PartialEq`.

use cgp::prelude::*;

use cgp::core::field::impls::CanDowncast;

#[derive(Debug, PartialEq, CgpData)]
pub enum Event {
    Key(char),
    Quit,
    Click(u16),
}

#[derive(Debug, PartialEq, CgpData)]
pub enum KeyboardEvent {
    Key(char),
    Quit,
}

pub fn check(event: Event) {
    assert_eq!(event.downcast(PhantomData::<KeyboardEvent>), Ok(KeyboardEvent::Quit));
}

fn main() {}
