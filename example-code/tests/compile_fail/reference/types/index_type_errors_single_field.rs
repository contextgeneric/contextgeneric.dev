//! `docs/reference/type-level/index_type.md`, *Errors*: with one field, rustc compares the
//! numbers.

use cgp::prelude::*;

use cgp::core::field::traits::HasField;
use cgp::core::field::types::Index;

#[derive(HasField)]
pub struct Count(pub u32);

pub fn sixth(count: &Count) {
    count.get_field(PhantomData::<Index<5>>);
}

fn main() {}
