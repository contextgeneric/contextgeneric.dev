//! Code from `docs/reference/type-level/cons.md` — *`Cons`*.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::types::{Cons, Nil};
    use cgp::prelude::*;

    pub trait Length {
        const LENGTH: usize;
    }

    impl Length for Nil {
        const LENGTH: usize = 0;
    }

    impl<Head, Tail> Length for Cons<Head, Tail>
    where
        Tail: Length,
    {
        const LENGTH: usize = 1 + Tail::LENGTH;
    }

    pub const ROW_LENGTH: usize = <Product![u32, String, bool] as Length>::LENGTH;

    #[test]
    fn the_walk_counts_the_entries() {
        assert_eq!(ROW_LENGTH, 3);
    }
}
