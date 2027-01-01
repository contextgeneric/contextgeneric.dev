//! `docs/reference/handlers/dispatch/match_with_value_handlers.md`, *A reference as the input*:
//! `ComputerRef` asks for every lifetime.

use cgp::prelude::*;

use cgp::extra::dispatch::MatchWithValueHandlersRef;
use cgp::extra::handler::{CanComputeRef, ComputerRefComponent};

#[derive(CgpData)]
pub enum Token<'a> {
    Word(&'a str),
}

#[cgp_computer]
pub fn show<Value: core::fmt::Display>(value: Value) -> String {
    value.to_string()
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerRefComponent: MatchWithValueHandlersRef<Show>,
    }
}

pub fn show_word(text: &str) -> String {
    App.compute_ref(PhantomData::<()>, &Token::Word(text))
}

fn main() {}
