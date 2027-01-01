//! Code from `docs/reference/extensible-data/optional-fields/set_optional.md` — *`SetOptional`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::field::impls::{HasOptionalBuilder, SetOptional};
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub struct Login {
        pub host: String,
        pub user: String,
    }

    pub fn has_duplicate(hosts: &[&str]) -> bool {
        let mut login = Login::optional_builder();

        for host in hosts {
            let (earlier, next) =
                login.set_optional(PhantomData::<Symbol!("host")>, (*host).to_owned());

            if earlier.is_some() {
                return true;
            }

            login = next;
        }

        false
    }

    #[test]
    fn the_second_host_is_a_duplicate() {
        assert!(has_duplicate(&["a", "b"]));
        assert!(!has_duplicate(&["a"]));
    }
}

/// ## Forms: a field is unset.
pub mod forms {
    use cgp::core::field::impls::IsOptional;
    use cgp::core::field::traits::UpdateField;
    use cgp::extra::field::impls::{HasOptionalBuilder, SetOptional};
    use cgp::prelude::*;

    use super::example::Login;

    #[test]
    fn the_host_is_none() {
        let login = Login::optional_builder().set(PhantomData::<Symbol!("host")>, "a".to_owned());

        let (old, login) =
            UpdateField::<Symbol!("host"), IsOptional>::update_field(login, PhantomData, None);

        assert_eq!(old.as_deref(), Some("a"));
        assert_eq!(login.host, None);
    }
}
