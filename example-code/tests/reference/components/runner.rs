//! Code from `docs/reference/handlers/components/runner.md` — *`CanRun`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/components/`.

/// The example at the top of the page.
pub mod example {
    use std::io;

    use cgp::extra::run::{CanRun, Runner, RunnerComponent};
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    pub struct CleanCache;

    #[cgp_impl(new RemoveCacheDir)]
    #[handle_error]
    impl<Code> Runner<Code> {
        async fn run(
            &self,
            _code: PhantomData<Code>,
            #[implicit] cache_dir: &str,
        ) -> Result<(), Error> {
            tokio::fs::remove_dir_all(cache_dir)
                .await
                .raise_and_wrap_error::<io::Error>("cannot remove {cache_dir}")
        }
    }

    #[derive(Clone, HasField)]
    pub struct App {
        pub cache_dir: String,
    }

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.run.RunnerComponent.CleanCache: RemoveCacheDir,
        }
    }

    pub async fn clean(app: &App) -> Result<(), anyhow::Error> {
        app.run(PhantomData::<CleanCache>).await
    }

    #[tokio::test]
    async fn the_directory_is_removed() {
        let dir = std::env::temp_dir().join("cgp-website-runner");
        std::fs::create_dir_all(&dir).unwrap();
        let app = App {
            cache_dir: dir.to_str().unwrap().to_owned(),
        };

        clean(&app).await.unwrap();

        assert!(!dir.exists());
        assert!(
            clean(&app)
                .await
                .unwrap_err()
                .to_string()
                .starts_with("cannot remove")
        );
    }
}

/// ## Forms: a context without the namespace.
pub mod forms {
    use cgp::core::error::error_type_provider;
    use cgp::extra::run::{Runner, RunnerComponent};
    use cgp::prelude::*;

    use super::example::CleanCache;

    #[cgp_impl(new DoNothing)]
    #[use_type(HasErrorType.Error)]
    impl<Code> Runner<Code> {
        async fn run(&self, _code: PhantomData<Code>) -> Result<(), Error> {
            Ok(())
        }
    }

    pub struct Plain;

    delegate_components! {
        Plain {
            open RunnerComponent;
            type error_type_provider::Error = anyhow::Error;

            @RunnerComponent.CleanCache: DoNothing,
        }
    }

    check_components! {
        Plain {
            RunnerComponent: CleanCache,
        }
    }
}
