//! Code from `docs/comparisons/row-polymorphism.md` — *Row polymorphism, structural typing, and
//! extensible data types*.

/// ## A struct is a closed row; `HasField` is row containment
pub mod a_struct_is_a_closed_row {
    use cgp::prelude::*;

    #[derive(HasField, HasFields)]
    pub struct Person {
        pub first_name: String,
        pub last_name: String,
    }

    #[cgp_fn]
    pub fn full_name(&self, #[implicit] first_name: &str, #[implicit] last_name: &str) -> String {
        format!("{first_name} {last_name}")
    }

    #[derive(HasField)]
    pub struct Employee {
        pub first_name: String,
        pub last_name: String,
        pub badge: u32,
    }

    #[test]
    fn any_context_with_the_fields_qualifies() {
        let person = Person {
            first_name: "Ada".to_owned(),
            last_name: "Lovelace".to_owned(),
        };
        let employee = Employee {
            first_name: "Ada".to_owned(),
            last_name: "Lovelace".to_owned(),
            badge: 36,
        };
        assert_eq!(person.full_name(), "Ada Lovelace");
        assert_eq!(employee.full_name(), "Ada Lovelace");
    }
}

/// ## Building a record is row combination
pub mod building_a_record_is_row_combination {
    use cgp::core::field::traits::FinalizeBuild;
    use cgp::core::field::traits::HasBuilder;
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub struct FooBar {
        pub foo: u64,
        pub bar: String,
    }

    #[derive(CgpData)]
    pub struct Baz {
        pub baz: bool,
    }

    #[derive(Debug, Eq, PartialEq, CgpData)]
    pub struct FooBarBaz {
        pub foo: u64,
        pub bar: String,
        pub baz: bool,
    }

    #[test]
    fn two_rows_combine_into_one() {
        use cgp::core::field::impls::CanBuildFrom;

        let combined: FooBarBaz = FooBarBaz::builder()
            .build_from(FooBar {
                foo: 1,
                bar: "bar".into(),
            })
            .build_from(Baz { baz: true })
            .finalize_build();

        assert_eq!(
            combined,
            FooBarBaz {
                foo: 1,
                bar: "bar".into(),
                baz: true,
            }
        );
    }
}

/// ## An enum is a row-typed sum; upcast and downcast are injection and branching
pub mod an_enum_is_a_row_typed_sum {
    use cgp::prelude::*;

    #[derive(Debug, Eq, PartialEq, CgpData)]
    pub enum Reading {
        Temperature(u64),
        Label(String),
    }

    #[derive(Debug, Eq, PartialEq, CgpData)]
    pub enum ExtendedReading {
        Temperature(u64),
        Label(String),
        Flag(bool),
    }

    #[test]
    fn upcast_is_injection_and_downcast_is_guarded_projection() {
        use cgp::core::field::impls::{CanDowncast, CanUpcast};

        let wide = Reading::Temperature(21).upcast(PhantomData::<ExtendedReading>);
        assert_eq!(wide, ExtendedReading::Temperature(21));

        let narrow = ExtendedReading::Label("north".to_owned()).downcast(PhantomData::<Reading>);
        assert_eq!(narrow.ok(), Some(Reading::Label("north".to_owned())));

        let narrow = ExtendedReading::Flag(true).downcast(PhantomData::<Reading>);
        assert!(narrow.is_err());
    }
}

/// ## Widening, narrowing, and handling variants
///
/// The part that handles the variants, with the enums of the part before it.
pub mod handling_variants {
    use core::fmt::Display;

    use cgp::core::component::UseDispatch;
    use cgp::prelude::*;

    use super::an_enum_is_a_row_typed_sum::{ExtendedReading, Reading};

    #[cgp_component(Formatter)]
    #[derive_dispatch]
    pub trait CanFormat<Value> {
        fn format(&self, #[dispatch] value: &Value) -> String;
    }

    #[cgp_impl(new FormatWithDisplay)]
    impl<Value: Display> Formatter<Value> {
        fn format(&self, value: &Value) -> String {
            value.to_string()
        }
    }

    #[cgp_impl(new FormatQuoted)]
    impl Formatter<String> {
        fn format(&self, value: &String) -> String {
            format!("\"{value}\"")
        }
    }

    pub struct App;

    delegate_components! {
        App {
            open FormatterComponent;

            @FormatterComponent.[u64, bool]: FormatWithDisplay,
            @FormatterComponent.String: FormatQuoted,
            @FormatterComponent.[Reading, ExtendedReading]: UseDispatch,
        }
    }

    check_components! {
        App {
            FormatterComponent: [Reading, ExtendedReading],
        }
    }

    #[test]
    fn both_enums_reach_the_same_handlers() {
        assert_eq!(App.format(&Reading::Temperature(21)), "21");
        assert_eq!(App.format(&Reading::Label("north".to_owned())), "\"north\"");
        assert_eq!(App.format(&ExtendedReading::Temperature(21)), "21");
        assert_eq!(App.format(&ExtendedReading::Flag(true)), "true");
    }
}
