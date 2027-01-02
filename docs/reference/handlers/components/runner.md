---
title: 'CanRun — run a task by its name'
description: 'The CGP component for the background tasks of an application: each task is named by a type, and the wiring table says what runs for it.'
sidebar_label: 'CanRun'
sidebar_position: 12
slug: /reference/components/runner
---

# `CanRun`

`CanRun` runs a task of an application, in [Context-Generic Programming (CGP)](/docs/). A type names
the task, and the wiring table says what runs for it. Unlike a [handler](./index.md), a task has no
input and no output.

```rust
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
```

Another application can name another provider for `CleanCache`.

## Forms

```rust
#[cgp_component(Runner)]
#[prefix(@cgp.extra.run in DefaultNamespace)]
#[async_trait]
#[derive_delegate(UseDelegate<Code>)]
#[use_type(HasErrorType.Error)]
pub trait CanRun<Code> {
    async fn run(&self, _code: PhantomData<Code>) -> Result<(), Error>;
}
```

Import `CanRun`, `Runner`, and the key `RunnerComponent` from `cgp::extra::run`. The context needs
an [error type](../../error-handling/has_error_type.md).

Each task has an entry, whose path ends with the type of the task. In a context that does not join
`DefaultNamespace`, write `open RunnerComponent;` and then `@RunnerComponent.CleanCache: ..`. In one
that does, both `open` and the plain key conflict with the namespace (`E0119`).

To spawn a task on another thread from generic code, use [`CanSendRun`](./send_runner.md).

Source:
[`lib.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-run/src/lib.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
