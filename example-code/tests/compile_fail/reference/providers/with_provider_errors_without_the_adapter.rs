//! `docs/reference/wiring/with_provider.md`, *the example*: a general provider is no provider
//! of the getter.

use cgp::prelude::*;

use cgp::core::field::traits::FieldGetter;

pub struct ReadVersion;

impl<Context, Tag> FieldGetter<Context, Tag> for ReadVersion {
    type Value = &'static str;

    fn get_field(_context: &Context, _tag: PhantomData<Tag>) -> &&'static str {
        &"1.0"
    }
}

#[cgp_getter]
pub trait HasVersion {
    fn version(&self) -> &&'static str;
}

pub struct App;

delegate_components! {
    App {
        VersionGetterComponent: ReadVersion,
    }
}

check_components! {
    App {
        VersionGetterComponent,
    }
}

fn main() {}
