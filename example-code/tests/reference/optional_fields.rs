//! Code from `docs/reference/extensible-data/optional-fields/index.md`, the page of the group.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// ## Example.
pub mod example {
    use cgp::extra::field::impls::{
        FinalizeOptional, HasOptionalBuilder, MissingField, SetOptional,
    };
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub struct Login {
        pub host: String,
        pub user: String,
    }

    pub fn parse_login(text: &str) -> Result<Login, MissingField> {
        let mut login = Login::optional_builder();

        for line in text.lines() {
            login = match line.split_once('=') {
                Some(("host", host)) => login.set(PhantomData::<Symbol!("host")>, host.to_owned()),
                Some(("user", user)) => login.set(PhantomData::<Symbol!("user")>, user.to_owned()),
                _ => login,
            };
        }

        login.finalize_optional()
    }

    #[test]
    fn the_last_host_counts() {
        let Ok(login) = parse_login("user=ada\nhost=a\nhost=b") else {
            panic!("both fields are set")
        };

        assert_eq!(login.host, "b");
        assert_eq!(login.user, "ada");
    }

    #[test]
    fn the_missing_field_is_named() {
        let Err(error) = parse_login("host=example.org") else {
            panic!("the user is missing")
        };

        assert_eq!(error.to_string(), "missing field: user");
    }
}

/// ## Rules for the group: the default of the struct, and a field that is an `Option`.
pub mod rules_for_the_group {
    use cgp::extra::field::impls::{
        CanFinalizeWithDefault, FinalizeOptional, HasOptionalBuilder, SetOptional,
    };
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub struct Config {
        pub port: u16,
    }

    impl Default for Config {
        fn default() -> Self {
            Self { port: 8080 }
        }
    }

    #[derive(CgpData)]
    pub struct Profile {
        pub nickname: Option<String>,
    }

    #[test]
    fn the_default_of_the_struct_is_not_used() {
        assert_eq!(Config::optional_builder().finalize_with_default().port, 0);
    }

    #[test]
    fn an_option_has_to_be_set() {
        assert!(Profile::optional_builder().finalize_optional().is_err());
        assert!(
            Profile::optional_builder()
                .set(PhantomData::<Symbol!("nickname")>, None)
                .finalize_optional()
                .is_ok_and(|profile| profile.nickname.is_none())
        );
    }
}
