//! `docs/reference/type-level/symbol.md`, *Forms*: the field of a tuple struct has an `Index`
//! as its tag.

use cgp::prelude::*;

use cgp::core::field::traits::HasField;

#[derive(HasField)]
pub struct Tally(pub u32, pub String);

pub fn first(tally: &Tally) {
    tally.get_field(PhantomData::<Symbol!("0")>);
}

fn main() {}
