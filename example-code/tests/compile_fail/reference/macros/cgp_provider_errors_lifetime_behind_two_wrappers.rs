//! `docs/reference/components/cgp_provider.md`, *Errors*: for a component with a lifetime, the error
//! stops at the inner wrapper, and does not name the missing field. This is an open bug.

use cgp::core::field::types::Life;
use cgp::prelude::*;

#[cgp_component(ReferenceGetter)]
pub trait HasReference<'a, T> {
    fn reference(&self, value: &'a T) -> &'a T;
}

#[cgp_impl(new Wrap<Inner>)]
#[use_provider(Inner: ReferenceGetter<'a, T>)]
impl<'a, T, Inner> ReferenceGetter<'a, T> {
    fn reference(&self, value: &'a T) -> &'a T {
        Inner::reference(self, value)
    }
}

#[cgp_impl(new ReadName)]
impl<'a, T> ReferenceGetter<'a, T> {
    fn reference(&self, #[implicit] name: &str, value: &'a T) -> &'a T {
        println!("{name}");
        value
    }
}

#[derive(HasField)]
pub struct App {
    pub port: u16,
}

delegate_components! {
    App {
        ReferenceGetterComponent: Wrap<Wrap<ReadName>>,
    }
}

check_components! {
    <'a> App {
        ReferenceGetterComponent: (Life<'a>, u8),
    }
}

fn main() {}
