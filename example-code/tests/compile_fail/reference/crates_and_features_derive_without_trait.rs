//! `docs/reference/crates-and-features.md`, *A derive without its trait*: the prelude has the
//! derive `HasField` alone.

use cgp::prelude::*;

#[derive(HasField)]
pub struct Person {
    pub name: String,
}

pub fn name_length<T>(value: &T) -> usize
where
    T: HasField<Symbol!("name"), Value = String>,
{
    value.get_field(PhantomData).len()
}

fn main() {}
