//! Code from `docs/reference/extensible-data/optional-fields/to_optional.md` — *`ToOptional`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::IntoBuilder;
    use cgp::extra::field::impls::{FinalizeOptional, MissingField, SetOptional, ToOptional};
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub struct Login {
        pub host: String,
        pub user: String,
    }

    pub fn switch_user(login: Login, users: &[&str]) -> Result<Login, MissingField> {
        let mut builder = login.into_builder().to_optional();

        for user in users {
            builder = builder.set(PhantomData::<Symbol!("user")>, (*user).to_owned());
        }

        builder.finalize_optional()
    }

    #[test]
    fn the_last_user_counts() {
        let Ok(login) = switch_user(
            Login {
                host: "a".to_owned(),
                user: "ada".to_owned(),
            },
            &["b", "c"],
        ) else {
            panic!("both fields are set")
        };

        assert_eq!(login.user, "c");
        assert_eq!(login.host, "a");
    }

    #[test]
    fn no_user_keeps_the_login() {
        assert!(
            switch_user(
                Login {
                    host: "a".to_owned(),
                    user: "ada".to_owned()
                },
                &[]
            )
            .is_ok_and(|login| login.user == "ada")
        );
    }
}
