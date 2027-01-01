//! `docs/reference/extensible-data/shapes/derive_build_field.md`, *Errors*: rustc compares the
//! two names.

use cgp::prelude::*;

use cgp::core::field::traits::{BuildField, HasBuilder, HasField};
#[derive(BuildField)]
pub struct Person {
    pub first_name: String,
    pub last_name: String,
}

pub fn read(first_name: String) {
    let partial = Person::builder().build_field(PhantomData::<Symbol!("first_name")>, first_name);
    partial.get_field(PhantomData::<Symbol!("last_name")>);
}

fn main() {}
