//! `docs/reference/type-level/symbol.md`, *Errors*: two spellings are two types.

use cgp::prelude::*;

pub fn rename(tag: PhantomData<Symbol!("firstName")>) -> PhantomData<Symbol!("first_name")> {
    tag
}

fn main() {}
