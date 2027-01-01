//! Code from `docs/reference/attributes/handle_error.md`.

pub mod example {
    use core::num::ParseIntError;
    use std::{fs, io};

    use cgp::prelude::*;

    #[cgp_fn]
    #[handle_error]
    pub fn load_level(&self, path: &str) -> Result<u32, Error> {
        let text = fs::read_to_string(path)
            .raise_and_wrap_error::<io::Error>("cannot read {path}")?;
        let level = text.trim().parse::<u32>().raise_error::<ParseIntError>()?;

        if level > 3 {
            return Err(raise_error!("level {level} is above 3"));
        }

        Ok(level)
    }
}

pub mod app {
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
        }
    }
}

pub mod magic_methods {
    use std::{fs, io};

    use cgp::prelude::*;

    use super::app::App;
    use super::example::LoadLevel;

    #[cgp_fn]
    #[uses(LoadLevel)]
    #[handle_error]
    pub fn load_user_level(&self, user: &str) -> Result<u32, Error> {
        self.load_level(&format!("users/{user}")).wrap_error("level of {user}")
    }

    #[cgp_fn]
    #[handle_error]
    pub fn load_text(&self, path: &str) -> Option<String> {
        fs::read_to_string(path).raise_error::<io::Error>().ok()
    }

    #[test]
    fn each_message_stands_in_front_of_the_error() {
        let error = App.load_user_level("ada").unwrap_err();
        assert_eq!(
            format!("{error:#}"),
            "level of ada: cannot read users/ada: No such file or directory (os error 2)"
        );
        assert_eq!(App.load_text("no-such-file"), None);
    }
}

pub mod source_types {
    use core::num::ParseIntError;
    use std::{fs, io};

    use cgp::prelude::*;

    use super::app::App;

    #[cgp_fn]
    #[handle_error(io::Error, ParseIntError)]
    pub fn read_level(&self, path: &str) -> Result<u32, Error> {
        let text = fs::read_to_string(path).raise_error()?;
        text.trim().parse::<u32>().raise_error()
    }

    #[test]
    fn the_listed_types_are_raised() {
        assert!(App.read_level("no-such-file").unwrap_err().is::<io::Error>());
    }
}

pub mod without_a_receiver {
    use core::num::ParseIntError;

    use cgp::prelude::*;

    use super::app::App;

    #[cgp_fn]
    #[handle_error]
    pub fn parse_level(text: &str) -> Result<u32, Error> {
        text.parse::<u32>().raise_error::<ParseIntError>()
    }

    #[test]
    fn the_context_type_is_enough() {
        assert_eq!(App::parse_level("2").unwrap(), 2);
    }
}

pub mod on_a_provider_or_a_module {
    use std::{fs, io};

    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_component(LevelLoader)]
    #[use_type(HasErrorType.Error)]
    pub trait CanLoadLevel {
        fn load_level(&self) -> Result<String, Error>;
    }

    #[cgp_impl(new LoadLevelFromFile)]
    #[handle_error]
    impl LevelLoader {
        fn load_level(&self, #[implicit] level_path: &str) -> Result<String, Error> {
            fs::read_to_string(level_path).raise_error::<io::Error>()
        }
    }

    #[cgp_module]
    #[handle_error]
    pub mod levels {
        use core::num::ParseIntError;

        pub fn parse_level(&self, text: &str) -> Result<u32, Error> {
            text.parse::<u32>().raise_error::<ParseIntError>()
        }

        pub fn parse_levels(&self, text: &str) -> Result<Vec<u32>, Error> {
            text.split(',')
                .map(|item| self.parse_level(item).wrap_error("level {item:?}"))
                .collect()
        }
    }

    #[derive(HasField)]
    pub struct App {
        pub level_path: String,
    }

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            LevelLoaderComponent: LoadLevelFromFile,
        }
    }

    check_components! {
        App {
            LevelLoaderComponent,
        }
    }

    #[test]
    fn both_forms_raise() {
        let app = App { level_path: "no-such-file".to_owned() };
        assert!(app.load_level().unwrap_err().is::<io::Error>());
        assert_eq!(app.parse_levels("1,2").unwrap(), [1, 2]);
        assert_eq!(
            format!("{:#}", app.parse_levels("1,x").unwrap_err()),
            "level \"x\": invalid digit found in string"
        );
    }
}

/// The expansion in the page's simplified form, with the function renamed.
pub mod expansion {
    use core::borrow::Borrow;
    use core::num::ParseIntError;

    use cgp::prelude::*;

    use super::app::App;

    #[cgp_fn]
    #[handle_error]
    pub fn check_level(&self, text: &str) -> Result<u32, Error> {
        let level = text.parse::<u32>().raise_and_wrap_error::<ParseIntError>("level {text}")?;

        if level > 3 {
            return Err(raise_error!("level {level} is above 3"));
        }

        Ok(level)
    }

    pub mod generated {
        use super::*;

        pub trait CheckLevel: HasErrorType {
            fn check_level(&self, text: &str) -> Result<u32, <Self as HasErrorType>::Error>;
        }

        impl<__Context__> CheckLevel for __Context__
        where
            Self: CanRaiseErrorWithContext<ParseIntError>
                + for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>
                + for<'__message> CanRaiseErrorWithContext<FormattedArguments<'__message>>,
            Self: HasErrorType,
        {
            fn check_level(&self, text: &str) -> Result<u32, <Self as HasErrorType>::Error> {
                let level = match text.parse::<u32>() {
                    Ok(__value__) => Ok(__value__),
                    Err(__error__) => Err(
                        <Self as CanWrapErrorWithContext<_>>::wrap_error_with_context(
                            Borrow::<Self>::borrow(&self),
                            <Self as CanRaiseErrorWithContext<ParseIntError>>::raise_error_with_context(
                                Borrow::<Self>::borrow(&self),
                                __error__,
                            ),
                            FormattedArguments::new(format_args!("level {text}")),
                        ),
                    ),
                }?;

                if level > 3 {
                    return Err(
                        <Self as CanRaiseErrorWithContext<_>>::raise_error_with_context(
                            Borrow::<Self>::borrow(&self),
                            FormattedArguments::new(format_args!("level {level} is above 3")),
                        ),
                    );
                }

                Ok(level)
            }
        }
    }

    #[test]
    fn the_listing_behaves_as_the_attribute() {
        for text in ["2", "4", "x"] {
            let real = CheckLevel::check_level(&App, text).map_err(|e| format!("{e:#}"));
            let shown = generated::CheckLevel::check_level(&App, text).map_err(|e| format!("{e:#}"));
            assert_eq!(real, shown);
        }
    }
}
