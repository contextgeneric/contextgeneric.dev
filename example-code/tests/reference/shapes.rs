//! Code from `docs/reference/extensible-data/shapes/index.md`, the page of the group.

/// ## Example.
pub mod example {
    use core::fmt::Display;

    use cgp::core::field::traits::ToFieldsRef;
    use cgp::core::field::types::{Cons, Field, Nil};
    use cgp::prelude::*;

    #[derive(HasFields)]
    pub struct Config {
        pub host: String,
        pub port: u16,
    }

    pub fn describe<'a, T>(value: &'a T) -> String
    where
        T: ToFieldsRef,
        T::FieldsRef<'a>: DescribeEntries,
    {
        value.to_fields_ref().describe_entries()
    }

    pub trait DescribeEntries {
        fn describe_entries(&self) -> String;
    }

    impl DescribeEntries for Nil {
        fn describe_entries(&self) -> String {
            String::new()
        }
    }

    impl<Tag, Value, Rest> DescribeEntries for Cons<Field<Tag, Value>, Rest>
    where
        Tag: Default + Display,
        Value: Display,
        Rest: DescribeEntries,
    {
        fn describe_entries(&self) -> String {
            let Cons(field, rest) = self;

            format!(
                "{}={};{}",
                Tag::default(),
                field.value,
                rest.describe_entries()
            )
        }
    }

    #[test]
    fn each_field_is_written() {
        assert_eq!(
            describe(&Config {
                host: "a".to_owned(),
                port: 80
            }),
            "host=a;port=80;"
        );
    }
}

/// ## The shape of a type: both ways to write it.
pub mod the_shape_of_a_type {
    use cgp::core::field::traits::HasFields;
    use cgp::core::field::types::Field;
    use cgp::prelude::*;

    use super::example::Config;

    /// Compiles only if the two types are one.
    pub fn same<T: ?Sized>(_: PhantomData<T>, _: PhantomData<T>) {}

    #[test]
    fn both_forms_are_the_shape() {
        same(
            PhantomData::<<Config as HasFields>::Fields>,
            PhantomData::<Struct! { host: String, port: u16 }>,
        );
        same(
            PhantomData::<Struct! { host: String, port: u16 }>,
            PhantomData::<Product![Field<Symbol!("host"), String>, Field<Symbol!("port"), u16>]>,
        );
    }
}
