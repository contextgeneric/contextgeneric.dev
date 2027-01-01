//! Code from `docs/reference/handlers/components/send_runner.md` — *`CanSendRun`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/components/`.

/// The two examples at the top of the page. The task and its provider are those of the page on
/// `CanRun`.
pub mod example {
    use cgp::extra::run::{CanSendRun, Runner, RunnerComponent};
    use cgp::prelude::*;

    #[cgp_impl(new RunInBackground<Task>)]
    #[uses(CanSendRun<Task>, Clone, Send)]
    #[use_type(HasErrorType.Error)]
    impl<Code, Task: 'static> Runner<Code>
    where
        Self: 'static,
    {
        async fn run(&self, _code: PhantomData<Code>) -> Result<(), Error> {
            let app = self.clone();

            tokio::spawn(async move {
                if let Err(error) = app.send_run(PhantomData::<Task>).await {
                    eprintln!("the task failed: {error:?}");
                }
            });

            Ok(())
        }
    }

    use cgp::extra::run::{CanRun, SendRunner, SendRunnerComponent};
    use cgp_error_anyhow::UseAnyhowError;

    pub struct CleanInBackground;

    #[cgp_impl(new SendCleanCache)]
    impl SendRunner<CleanCache> for App {
        async fn send_run(&self, code: PhantomData<CleanCache>) -> Result<(), anyhow::Error> {
            self.run(code).await
        }
    }

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.run.RunnerComponent.CleanCache: RemoveCacheDir,
            @cgp.extra.run.RunnerComponent.CleanInBackground: RunInBackground<CleanCache>,
            @cgp.extra.run.SendRunnerComponent.CleanCache: SendCleanCache,
        }
    }

    use super::super::runner::example::{CleanCache, RemoveCacheDir};

    #[derive(Clone, HasField)]
    pub struct App {
        pub cache_dir: String,
    }

    #[tokio::test]
    async fn the_cache_is_cleaned_meanwhile() {
        let dir = std::env::temp_dir().join("cgp-website-send-runner");
        std::fs::create_dir_all(&dir).unwrap();
        let app = App {
            cache_dir: dir.to_str().unwrap().to_owned(),
        };

        app.run(PhantomData::<CleanInBackground>).await.unwrap();

        for _ in 0..500 {
            if !dir.exists() {
                return;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }

        panic!("the task did not run");
    }
}

/// ## Forms: the direct impl, in a context without the namespace.
pub mod forms {
    use std::io;

    use cgp::core::error::error_type_provider;
    use cgp::extra::run::{CanRun, CanSendRun, Runner, RunnerComponent};
    use cgp::prelude::*;

    use super::super::runner::example::CleanCache;

    #[cgp_impl(new DoNothing)]
    #[use_type(HasErrorType.Error)]
    impl<Code> Runner<Code> {
        async fn run(&self, _code: PhantomData<Code>) -> Result<(), Error> {
            Ok(())
        }
    }

    pub struct App;

    delegate_components! {
        App {
            open RunnerComponent;
            type error_type_provider::Error = io::Error;

            @RunnerComponent.CleanCache: DoNothing,
        }
    }

    impl CanSendRun<CleanCache> for App {
        async fn send_run(&self, code: PhantomData<CleanCache>) -> Result<(), io::Error> {
            self.run(code).await
        }
    }

    #[tokio::test]
    async fn the_task_runs() {
        tokio::spawn(async { App.send_run(PhantomData::<CleanCache>).await })
            .await
            .unwrap()
            .unwrap();
    }
}
