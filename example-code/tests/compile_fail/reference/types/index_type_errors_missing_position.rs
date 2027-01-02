//! `docs/reference/type-level/index_type.md`, *Errors*: the struct has two fields.

use cgp::prelude::*;

use cgp::core::field::traits::HasField;
use cgp::core::field::types::Index;

#[derive(HasField)]
pub struct Tally(pub u32, pub String);

pub fn sixth(tally: &Tally) {
    tally.get_field(PhantomData::<Index<5>>);
}

fn main() {}
