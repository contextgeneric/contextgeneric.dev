//! Code from `docs/reference/extensible-data/maps/index.md`, the page of the group.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// ## Example.
pub mod example {
    use cgp::core::field::impls::IsPresent;
    use cgp::core::field::traits::{FinalizeBuild, IntoBuilder, TransformMap, TransformMapFields};
    use cgp::prelude::*;

    pub struct Trim;

    impl TransformMap<IsPresent, IsPresent, String> for Trim {
        fn transform_mapped(value: String) -> String {
            value.trim().to_owned()
        }
    }

    #[derive(CgpData)]
    pub struct Contact {
        pub name: String,
        pub city: String,
    }

    pub fn clean(contact: Contact) -> Contact {
        TransformMapFields::<Trim, IsPresent>::transform_map_fields(contact.into_builder())
            .finalize_build()
    }

    #[test]
    fn both_fields_are_trimmed() {
        let contact = clean(Contact {
            name: " Ada ".to_owned(),
            city: "London ".to_owned(),
        });

        assert_eq!(contact.name, "Ada");
        assert_eq!(contact.city, "London");
    }
}

/// ## How a field is stored: the four rows of the table.
pub mod how_a_field_is_stored {
    use cgp::core::field::impls::{IsNothing, IsOptional, IsPresent, IsVoid};
    use cgp::core::field::traits::MapType;
    use cgp::core::field::types::Void;

    pub fn present<T>(value: <IsPresent as MapType>::Map<T>) -> T {
        value
    }

    pub fn nothing<T>(_: <IsNothing as MapType>::Map<T>) {}

    pub fn optional<T>(value: <IsOptional as MapType>::Map<T>) -> Option<T> {
        value
    }

    pub fn void<T>(value: <IsVoid as MapType>::Map<T>) -> Void {
        value
    }

    #[test]
    fn the_values_are_of_these_types() {
        nothing::<u8>(());

        assert_eq!(present(1), 1);
        assert_eq!(optional(Some(1)), Some(1));
    }
}
