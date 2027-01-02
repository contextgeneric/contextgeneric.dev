//! `docs/reference/checking/is_provider_for.md`, *Errors*: an open bug: rustc does not name
//! what the innermost provider lacks.

use cgp::prelude::*;

use cgp::core::field::types::Life;

#[cgp_component(Namer)]
pub trait CanName<'a, T> {
    fn name_of(&self, value: &'a T) -> String;
}

#[cgp_impl(new GetName)]
impl<'a, T> Namer<'a, T> {
    fn name_of(&self, _value: &'a T, #[implicit] name: &str) -> String {
        name.to_owned()
    }
}

#[cgp_impl(new Wrap<Inner>)]
#[use_provider(Inner: Namer<'a, T>)]
impl<'a, T, Inner> Namer<'a, T> {
    fn name_of(&self, value: &'a T) -> String {
        Inner::name_of(self, value)
    }
}

pub struct App;

delegate_components! {
    App {
        NamerComponent: Wrap<Wrap<GetName>>,
    }
}

check_components! {
    App {
        NamerComponent: (Life<'static>, u8),
    }
}

fn main() {}
