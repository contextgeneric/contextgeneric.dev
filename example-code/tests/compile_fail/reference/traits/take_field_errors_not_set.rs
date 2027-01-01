//! `docs/reference/extensible-data/builder-traits/take_field.md`, *Errors*: there is no first
//! name to take.

use cgp::prelude::*;

use cgp::core::field::traits::{HasBuilder, TakeField};

#[derive(BuildField)]
pub struct Person {
    pub first_name: String,
    pub last_name: String,
}

pub fn take_nothing() {
    Person::builder().take_field(PhantomData::<Symbol!("first_name")>);
}

fn main() {}
