//! `docs/reference/fields/mut_field_getter.md`, *Errors*: `UseContext` does not implement the
//! trait. This is an open bug.

use cgp::prelude::*;

use cgp::core::component::WithContext;

#[cgp_getter]
pub trait HasCounter {
    fn counter(&mut self) -> &mut u64;
}

#[derive(HasField)]
pub struct App {
    pub counter: u64,
}

delegate_components! {
    App {
        CounterGetterComponent: WithContext,
    }
}

check_components! {
    App {
        CounterGetterComponent,
    }
}

fn main() {}
