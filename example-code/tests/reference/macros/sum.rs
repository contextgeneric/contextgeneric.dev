//! Code from `docs/reference/type-level/sum.md` — *`Sum!`*.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::types::Either;
    use cgp::prelude::*;

    pub type Token = Sum![u32, String, bool];

    pub fn text(text: &str) -> Token {
        Either::Right(Either::Left(text.to_owned()))
    }

    pub fn length(token: Token) -> usize {
        match token {
            Either::Left(number) => number.to_string().len(),
            Either::Right(Either::Left(text)) => text.len(),
            Either::Right(Either::Right(Either::Left(_))) => 1,
        }
    }

    #[test]
    fn each_alternative_has_a_length() {
        assert_eq!(length(text("four")), 4);
        assert_eq!(length(Either::Left(12)), 2);
        assert_eq!(length(Either::Right(Either::Right(Either::Left(true)))), 1);
    }
}

/// ## Expansion.
pub mod expansion {
    use cgp::core::field::types::{Either, Void};
    use cgp::prelude::*;

    /// Compiles only if the two types are one.
    pub fn same<T: ?Sized>(_: PhantomData<T>, _: PhantomData<T>) {}

    #[test]
    fn the_macro_writes_cells() {
        same(
            PhantomData::<Sum![u8, u16, u32]>,
            PhantomData::<Either<u8, Either<u16, Either<u32, Void>>>>,
        );
        same(PhantomData::<Sum![]>, PhantomData::<Void>);
        same(PhantomData::<Sum![u8,]>, PhantomData::<Either<u8, Void>>);
    }
}
