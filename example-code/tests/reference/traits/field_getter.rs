//! Code from `docs/reference/fields/field_getter.md` — *`FieldGetter`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page, and the table of ## Forms.
pub mod example {
    use cgp::core::field::traits::{FieldGetter, HasField};
    use cgp::prelude::*;

    pub struct Profile {
        pub display_name: String,
    }

    pub struct ReadDisplayName;

    impl<Context, Tag> FieldGetter<Context, Tag> for ReadDisplayName
    where
        Context: HasField<Symbol!("profile"), Value = Profile>,
    {
        type Value = String;

        fn get_field(context: &Context, _tag: PhantomData<Tag>) -> &String {
            &context.get_field(PhantomData).display_name
        }
    }

    #[cgp_fn]
    pub fn greeting(&self, #[implicit(ReadDisplayName)] name: &String) -> String {
        format!("Hello, {name}!")
    }

    use cgp::core::component::WithProvider;

    #[cgp_getter]
    pub trait HasName {
        fn name(&self) -> &String;
    }

    #[derive(HasField)]
    pub struct Account {
        pub profile: Profile,
    }

    delegate_components! {
        Account {
            NameGetterComponent: WithProvider<ReadDisplayName>,
        }
    }

    check_components! {
        Account {
            NameGetterComponent,
        }
    }

    #[test]
    fn the_provider_serves_both() {
        let account = Account { profile: Profile { display_name: "ada".to_owned() } };
        assert_eq!(account.greeting(), "Hello, ada!");
        assert_eq!(account.name(), "ada");
    }
}
