//! Code from `docs/reference/extensible-data/maps/transform_map_fields.md` — *`TransformMapFields`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::impls::IsPresent;
    use cgp::core::field::traits::{FinalizeBuild, IntoBuilder, TransformMap, TransformMapFields};

    pub struct Trim;

    impl TransformMap<IsPresent, IsPresent, String> for Trim {
        fn transform_mapped(value: String) -> String {
            value.trim().to_owned()
        }
    }

    pub fn trimmed<T, Partial>(value: T) -> T
    where
        T: IntoBuilder<Builder: TransformMapFields<Trim, IsPresent, Output = Partial>>,
        Partial: FinalizeBuild<Target = T>,
    {
        value.into_builder().transform_map_fields().finalize_build()
    }

    use cgp::prelude::*;

    #[derive(CgpData)]
    pub struct Contact {
        pub name: String,
        pub city: String,
    }

    #[test]
    fn both_fields_are_trimmed() {
        let contact = trimmed(Contact {
            name: " Ada ".to_owned(),
            city: "London ".to_owned(),
        });

        assert_eq!(contact.name, "Ada");
        assert_eq!(contact.city, "London");
    }
}

/// ## Forms: the order of the fields.
pub mod forms {
    use core::cell::RefCell;

    use cgp::core::field::impls::IsPresent;
    use cgp::core::field::traits::{IntoBuilder, TransformMap, TransformMapFields};
    use cgp::prelude::*;

    thread_local! {
        static SEEN: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
    }

    pub struct Record;

    impl TransformMap<IsPresent, IsPresent, u32> for Record {
        fn transform_mapped(value: u32) -> u32 {
            SEEN.with(|seen| seen.borrow_mut().push(value));
            value
        }
    }

    #[derive(CgpData)]
    pub struct Triple {
        pub a: u32,
        pub b: u32,
        pub c: u32,
    }

    #[test]
    fn the_last_field_comes_first() {
        let triple = Triple { a: 1, b: 2, c: 3 }.into_builder();
        TransformMapFields::<Record, IsPresent>::transform_map_fields(triple);

        SEEN.with(|seen| assert_eq!(*seen.borrow(), [3, 2, 1]));
    }
}

/// ## Errors: the two parameters named.
pub mod errors {
    use cgp::core::field::impls::IsPresent;
    use cgp::core::field::traits::{FinalizeBuild, IntoBuilder, TransformMapFields};

    use super::example::{Contact, Trim};

    pub fn clean(contact: Contact) -> Contact {
        TransformMapFields::<Trim, IsPresent>::transform_map_fields(contact.into_builder())
            .finalize_build()
    }

    #[test]
    fn the_call_works() {
        let contact = clean(Contact {
            name: " Ada ".to_owned(),
            city: String::new(),
        });

        assert_eq!(contact.name, "Ada");
        assert_eq!(contact.city, "");
    }
}
