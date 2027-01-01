---
title: 'CanSendRun — a task for another thread'
description: 'The CGP component whose task has a Send future, so that generic code can hand it to tokio::spawn, with the one provider that each context writes for it.'
sidebar_label: 'CanSendRun'
sidebar_position: 13
slug: /reference/components/send_runner
---

# `CanSendRun`

`CanSendRun` is [`CanRun`](./runner.md) with a future that is
[`Send`](https://doc.rust-lang.org/std/marker/trait.Send.html), in [Context-Generic Programming
(CGP)](/docs/). Generic code needs it to hand a task to a spawner. This provider runs any task in
the background:

```rust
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
```

The `App` of the page on [`CanRun`](./runner.md) offers its task `CleanCache` in this form. Its
provider calls `run` and adds nothing:

```rust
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
```

`app.run(PhantomData::<CleanInBackground>).await` now returns without waiting for the cache.

## Forms

```rust
#[cgp_component(SendRunner)]
#[prefix(@cgp.extra.run in DefaultNamespace)]
#[derive_delegate(UseDelegate<Code>)]
#[use_type(HasErrorType.Error)]
pub trait CanSendRun<Code> {
    fn send_run(&self, _code: PhantomData<Code>) -> impl Future<Output = Result<(), Error>> + Send;
}
```

Import `CanSendRun`, `SendRunner`, and the key `SendRunnerComponent` from `cgp::extra::run`.

**The provider names its context and its task,** as `SendRunner<CleanCache> for App`. The compiler
can then look into the future of `run`, and sees whether it is `Send`. Generic code sees only the
trait `CanRun`, which does not promise it. So each task that generic code spawns needs such a
provider. [Recovering `Send` bounds](/docs/concepts/send-bounds) explains why.

A context that does not join `DefaultNamespace` can implement the trait directly instead:

```rust
impl CanSendRun<CleanCache> for App {
    async fn send_run(&self, code: PhantomData<CleanCache>) -> Result<(), anyhow::Error> {
        self.run(code).await
    }
}
```

In a context that joins it, this impl conflicts with the namespace (`E0119`).

Source:
[`lib.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-run/src/lib.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
