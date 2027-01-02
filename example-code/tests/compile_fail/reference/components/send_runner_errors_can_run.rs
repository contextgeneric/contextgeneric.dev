//! `docs/reference/handlers/components/send_runner.md`, *Forms*: `CanRun` does not promise
//! `Send`.

use cgp::prelude::*;

use cgp::extra::run::{CanRun, Runner, RunnerComponent};

#[cgp_impl(new RunInBackground<Task>)]
#[uses(CanRun<Task>, Clone, Send)]
#[use_type(HasErrorType.Error)]
impl<Code, Task: 'static> Runner<Code>
where
    Self: 'static,
{
    async fn run(&self, _code: PhantomData<Code>) -> Result<(), Error> {
        let app = self.clone();

        tokio::spawn(async move {
            if let Err(error) = app.run(PhantomData::<Task>).await {
                eprintln!("the task failed: {error:?}");
            }
        });

        Ok(())
    }
}

fn main() {}
