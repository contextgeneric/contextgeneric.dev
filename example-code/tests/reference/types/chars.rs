//! Code from `docs/reference/type-level/chars.md` — *`Chars`*.

/// The type at the top of the page.
pub mod example {
    use cgp::core::field::types::{Chars, Nil, Symbol};
    use cgp::prelude::*;

    pub type Listed = Symbol<2, Chars<'h', Chars<'i', Nil>>>;

    pub fn same_name(name: PhantomData<Symbol!("hi")>) -> PhantomData<Listed> {
        name
    }
}
