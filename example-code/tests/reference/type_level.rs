//! Code from `docs/reference/type-level/index.md`, the page of the group.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/type_level/`.

/// ## The long forms. The page leaves out the characters of the path.
pub mod the_long_forms {
    use cgp::core::base::types::PathCons;
    use cgp::core::field::types::{Chars, Cons, Either, Nil, Symbol, Void};
    use cgp::prelude::*;

    pub struct A;

    pub struct B;

    pub struct Foo;

    /// Compiles only if the two types are one.
    pub fn same<T: ?Sized>(_: PhantomData<T>, _: PhantomData<T>) {}

    #[test]
    fn each_short_form_is_its_long_form() {
        same(
            PhantomData::<Symbol!("abc")>,
            PhantomData::<Symbol<3, Chars<'a', Chars<'b', Chars<'c', Nil>>>>>,
        );
        same(
            PhantomData::<Product![A, B]>,
            PhantomData::<Cons<A, Cons<B, Nil>>>,
        );
        same(
            PhantomData::<Sum![A, B]>,
            PhantomData::<Either<A, Either<B, Void>>>,
        );
        same(
            PhantomData::<Path!(@app.Foo)>,
            PhantomData::<
                PathCons<Symbol<3, Chars<'a', Chars<'p', Chars<'p', Nil>>>>, PathCons<Foo, Nil>>,
            >,
        );
        assert_eq!(core::mem::size_of::<Symbol!("abc")>(), 0);
        assert_eq!(core::mem::size_of::<Path!(@app.Foo)>(), 0);
    }
}

/// ## Lists that generic code walks.
pub mod lists_that_generic_code_walks {
    use cgp::core::field::traits::{HasFields, StaticString};
    use cgp::core::field::types::{Cons, Field, Nil};
    use cgp::prelude::*;

    pub trait FieldNames {
        fn field_names() -> Vec<&'static str>;
    }

    impl FieldNames for Nil {
        fn field_names() -> Vec<&'static str> {
            Vec::new()
        }
    }

    impl<Tag, Value, Rest> FieldNames for Cons<Field<Tag, Value>, Rest>
    where
        Tag: StaticString,
        Rest: FieldNames,
    {
        fn field_names() -> Vec<&'static str> {
            let mut names = vec![Tag::VALUE];
            names.extend(Rest::field_names());
            names
        }
    }

    #[derive(HasFields)]
    pub struct Person {
        pub name: String,
        pub age: u8,
    }

    pub fn person_field_names() -> Vec<&'static str> {
        <Person as HasFields>::Fields::field_names()
    }

    #[test]
    fn the_names_of_the_fields() {
        assert_eq!(person_field_names(), ["name", "age"]);
    }
}
