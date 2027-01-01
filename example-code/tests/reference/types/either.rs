//! Code from `docs/reference/type-level/either.md` — *`Either`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/types/`.

/// The example at the top of the page.
pub mod example {
    use core::fmt::Display;

    use cgp::core::field::types::{Either, Void};
    use cgp::prelude::*;

    pub trait Describe {
        fn describe(&self) -> String;
    }

    impl<Head, Tail> Describe for Either<Head, Tail>
    where
        Head: Display,
        Tail: Describe,
    {
        fn describe(&self) -> String {
            match self {
                Either::Left(head) => head.to_string(),
                Either::Right(tail) => tail.describe(),
            }
        }
    }

    impl Describe for Void {
        fn describe(&self) -> String {
            match *self {}
        }
    }

    pub fn describe_flag(flag: bool) -> String {
        let token: Sum![u32, bool] = Either::Right(Either::Left(flag));

        token.describe()
    }

    #[test]
    fn the_walk_finds_the_value() {
        assert_eq!(describe_flag(true), "true");
    }
}
