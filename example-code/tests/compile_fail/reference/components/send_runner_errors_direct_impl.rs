//! `docs/reference/handlers/components/send_runner.md`, *Forms*: the namespace has a route for
//! the key.

use cgp::prelude::*;

use std::io;

use cgp::extra::run::{CanRun, CanSendRun, Runner, RunnerComponent};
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

impl CanSendRun<CleanCache> for App {
    async fn send_run(&self, code: PhantomData<CleanCache>) -> Result<(), anyhow::Error> {
        self.run(code).await
    }
}

fn main() {}
