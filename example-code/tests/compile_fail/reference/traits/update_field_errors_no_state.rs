//! `docs/reference/extensible-data/builder-traits/update_field.md`, *Errors*: the new state
//! does not follow from the value.

use cgp::prelude::*;

use cgp::core::field::traits::{HasBuilder, UpdateField};

#[derive(BuildField)]
pub struct Person {
    pub first_name: String,
    pub last_name: String,
}

pub fn set() {
    let (_old, _partial) =
        Person::builder().update_field(PhantomData::<Symbol!("first_name")>, "Ada".to_owned());
}

fn main() {}
