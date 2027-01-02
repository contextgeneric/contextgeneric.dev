//! `docs/reference/extensible-data/casts/index.md`, *Example*: no handler takes the `Press`.

use cgp::prelude::*;

use cgp::core::field::impls::{CanDowncast, CanDowncastFields};
use cgp::core::field::traits::FinalizeExtractResult;

#[derive(CgpData)]
pub enum Event {
    Key(char),
    Quit,
    Press,
    Click(u16),
    Scroll(i32),
}

#[derive(CgpData)]
pub enum KeyboardEvent {
    Key(char),
    Quit,
}

#[derive(CgpData)]
pub enum MouseEvent {
    Click(u16),
    Scroll(i32),
}

pub fn handle(event: Event) -> String {
    match event.downcast(PhantomData::<KeyboardEvent>) {
        Ok(event) => handle_keyboard(event),
        Err(rest) => handle_mouse(
            rest.downcast_fields(PhantomData::<MouseEvent>)
                .finalize_extract_result(),
        ),
    }
}

pub fn handle_keyboard(_event: KeyboardEvent) -> String {
    String::new()
}

pub fn handle_mouse(_event: MouseEvent) -> String {
    String::new()
}

fn main() {}
