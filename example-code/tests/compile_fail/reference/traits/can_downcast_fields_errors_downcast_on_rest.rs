//! `docs/reference/extensible-data/casts/can_downcast_fields.md`, *Errors*: the rest is no
//! enum.

use cgp::prelude::*;

use cgp::core::field::impls::CanDowncast;
use cgp::core::field::traits::FinalizeExtractResult;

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
pub enum MouseEvent {
    Click(u16),
}

pub fn device(event: Event) -> &'static str {
    match event.downcast(PhantomData::<KeyboardEvent>) {
        Ok(_) => "keyboard",
        Err(rest) => {
            let MouseEvent::Click(_) = rest
                .downcast(PhantomData::<MouseEvent>)
                .finalize_extract_result();

            "mouse"
        }
    }
}

fn main() {}
