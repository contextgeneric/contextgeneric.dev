//! Code from `docs/reference/extensible-data/shapes/has_fields.md` — *`HasFields`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::HasFields;
    use cgp::core::field::types::{Cons, Nil};
    use cgp::prelude::*;

    pub trait CountEntries {
        const COUNT: usize;
    }

    impl CountEntries for Nil {
        const COUNT: usize = 0;
    }

    impl<Entry, Rest: CountEntries> CountEntries for Cons<Entry, Rest> {
        const COUNT: usize = 1 + Rest::COUNT;
    }

    #[derive(HasFields)]
    pub struct Person {
        pub name: String,
        pub age: u8,
    }

    pub fn field_count<T>() -> usize
    where
        T: HasFields,
        T::Fields: CountEntries,
    {
        T::Fields::COUNT
    }

    #[test]
    fn the_entries_are_counted() {
        assert_eq!(field_count::<Person>(), 2);
    }
}

/// ## Forms: a fixed shape in a bound.
pub mod forms {
    use cgp::core::field::traits::HasFields;
    use cgp::prelude::*;

    use super::example::Person;

    pub fn fixed_shape<T>()
    where
        T: HasFields<Fields = Struct! { name: String, age: u8 }>,
    {
    }

    #[test]
    fn a_person_has_this_shape() {
        fixed_shape::<Person>();
    }
}
