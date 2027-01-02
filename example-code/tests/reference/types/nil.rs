//! Code from `docs/reference/type-level/nil.md` — *`Nil`*.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::ToFields;
    use cgp::core::field::types::Nil;
    use cgp::prelude::*;

    #[derive(HasFields)]
    pub struct Marker;

    pub fn empty_lists() -> [Nil; 3] {
        [Nil, product![], Marker.to_fields()]
    }

    #[test]
    fn all_are_equal() {
        assert_eq!(empty_lists(), [Nil, Nil, Nil]);
    }
}
