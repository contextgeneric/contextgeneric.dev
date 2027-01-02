//! Code from `docs/reference/type-level/void.md` — *`Void`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/types/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::types::Either;
    use cgp::prelude::*;

    pub type Token = Sum![u32, bool];

    pub fn weight(token: Token) -> u32 {
        match token {
            Either::Left(number) => number,
            Either::Right(Either::Left(_)) => 1,
        }
    }

    pub fn weight_by_reference(token: &Token) -> u32 {
        match token {
            Either::Left(number) => *number,
            Either::Right(Either::Left(_)) => 1,
            Either::Right(Either::Right(void)) => match *void {},
        }
    }

    #[test]
    fn both_functions_agree() {
        assert_eq!(weight_by_reference(&Either::Left(3)), 3);
        assert_eq!(weight_by_reference(&Either::Right(Either::Left(true))), 1);
        assert_eq!(weight(Either::Left(3)), 3);
        assert_eq!(weight(Either::Right(Either::Left(true))), 1);
    }
}

/// ## Forms: a branch that has a `Void`, and a `Result` without an error.
pub mod forms {
    use cgp::core::field::traits::FinalizeExtractResult;
    use cgp::core::field::types::Void;

    pub fn never(void: Void) -> u32 {
        match void {}
    }

    #[test]
    fn the_result_has_its_value() {
        let result: Result<u32, Void> = Ok(5);

        assert_eq!(result.finalize_extract_result(), 5);
    }
}
