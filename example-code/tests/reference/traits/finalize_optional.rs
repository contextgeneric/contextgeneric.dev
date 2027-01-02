//! Code from `docs/reference/extensible-data/optional-fields/finalize_optional.md` — *`FinalizeOptional`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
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

    pub fn login_without_user(host: String) -> Result<Login, MissingField> {
        Login::optional_builder()
            .set(PhantomData::<Symbol!("host")>, host)
            .finalize_optional()
    }

    #[test]
    fn the_user_is_missing() {
        let Err(error) = login_without_user("a".to_owned()) else {
            panic!("the user is missing")
        };

        assert_eq!(error.name, "user");
    }
}

/// ## Forms: the order of the check, and the error.
pub mod forms {
    use cgp::extra::field::impls::{FinalizeOptional, HasOptionalBuilder, MissingField};

    use super::example::Login;

    pub fn empty_login() -> anyhow::Result<Login> {
        Ok(Login::optional_builder().finalize_optional()?)
    }

    #[test]
    fn the_first_field_is_named() {
        let Err(error) = Login::optional_builder().finalize_optional() else {
            panic!("both fields are missing")
        };
        let MissingField { name, .. } = error;

        assert_eq!(name, "host");
        assert_eq!(error, MissingField::new("host"));
    }

    #[test]
    fn the_question_mark_converts_it() {
        let Err(error) = empty_login() else {
            panic!("both fields are missing")
        };

        assert_eq!(error.to_string(), "missing field: host");
    }
}
