//! `docs/reference/extensible-data/builder-traits/take_field.md`, *the opening*: the first name
//! is missing at the end.

use cgp::prelude::*;

use cgp::core::field::traits::{FinalizeBuild, IntoBuilder, TakeField};

#[derive(BuildField)]
pub struct Person {
    pub first_name: String,
    pub last_name: String,
}

pub fn lose(person: Person) -> Person {
    let (_first_name, rest) = person
        .into_builder()
        .take_field(PhantomData::<Symbol!("first_name")>);

    rest.finalize_build()
}

fn main() {}
