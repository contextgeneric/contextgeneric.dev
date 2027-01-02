//! Code from `docs/reference/fields/mref.md` — *`MRef`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/types/`.

/// The example at the top of the page, with the call that it describes.
pub mod example {
    use cgp::core::field::impls::UseField;
    use cgp::core::field::types::MRef;
    use cgp::prelude::*;

    #[cgp_getter]
    pub trait HasGreeting {
        fn greeting(&self) -> MRef<'_, String>;
    }

    #[cgp_impl(new BuildGreeting)]
    impl GreetingGetter {
        fn greeting(&self, #[implicit] name: &str) -> MRef<'_, String> {
            MRef::Owned(format!("Hello, {name}!"))
        }
    }

    #[derive(HasField)]
    pub struct Stored {
        pub greeting: String,
    }

    #[derive(HasField)]
    pub struct Computed {
        pub name: String,
    }

    delegate_components! {
        Stored {
            GreetingGetterComponent: UseField<Symbol!("greeting")>,
        }
    }

    delegate_components! {
        Computed {
            GreetingGetterComponent: BuildGreeting,
        }
    }

    check_components! {
        Stored {
            GreetingGetterComponent,
        }
    }

    check_components! {
        #[check_trait(CheckComputed)]
        Computed {
            GreetingGetterComponent,
        }
    }

    fn shout<T: HasGreeting>(context: &T) -> String {
        context.greeting().to_uppercase()
    }

    #[test]
    fn both_contexts_greet() {
        assert_eq!(shout(&Stored { greeting: "Hi".to_owned() }), "HI");
        assert_eq!(shout(&Computed { name: "Ada".to_owned() }), "HELLO, ADA!");
    }
}

/// ## Forms: reading, building, and taking the value.
pub mod forms {
    use cgp::core::field::types::MRef;

    #[test]
    fn the_forms_work() {
        let name = "Ada".to_owned();
        let borrowed: MRef<'_, String> = (&name).into();
        let owned = MRef::from("Ada".to_owned());
        assert_eq!(*borrowed, *owned);

        let cloned: String = owned.clone();
        let taken: String = borrowed.get_or_clone();
        assert_eq!(cloned, taken);
        assert_eq!(AsRef::<String>::as_ref(&owned), "Ada");
    }
}

/// A path to the type in a getter, which the macro takes as the plain name.
pub mod a_path_in_a_getter {
    use cgp::prelude::*;

    #[cgp_getter]
    pub trait HasGreeting {
        fn greeting(&self) -> cgp::core::field::types::MRef<'_, String>;
    }
}
