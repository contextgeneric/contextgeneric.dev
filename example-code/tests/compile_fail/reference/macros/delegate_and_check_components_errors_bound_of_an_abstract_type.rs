//! `docs/reference/checking/delegate_and_check_components.md`, *What it checks*: the type of a
//! `type` statement lacks a bound.

use cgp::prelude::*;

#[cgp_type]
pub trait HasWidthType {
    type Width: Copy;
}

pub struct App;

delegate_and_check_components! {
    App {
        type width_type_provider::Width = String;
    }
}

fn main() {}
