---
title: 'CanLogWithContext — record with the context'
description: 'The CGP component that records a log line from a method with &self, with a logger that writes into the context for a test.'
sidebar_label: 'CanLogWithContext'
sidebar_position: 3
slug: /reference/components/can_log_with_context
---

# `CanLogWithContext`

`CanLogWithContext<Level, Detail>` records one line of a [log](./index.md), and gives the provider
the context. It is the component of [Context-Generic Programming (CGP)](/docs/) that
[`#[handle_log]`](./handle_log.md) calls in every function with a receiver.

A provider can therefore write into the context. This one keeps the lines in a field, so that a test
can read them:

```rust
use core::cell::RefCell;
use core::fmt::Debug;

use cgp::core::log::{EnableLog, LoggerWithContext, LoggerWithContextComponent};
use cgp::prelude::*;

#[cgp_impl(new RecordLog)]
impl<'a, Level: Debug> LoggerWithContext<Level, LogEvent<'a>> {
    fn log_with_context(
        &self,
        #[implicit] log_lines: &RefCell<Vec<String>>,
        level: Level,
        event: LogEvent<'a>,
    ) {
        log_lines
            .borrow_mut()
            .push(format!("{level:?} {}", event.message));
    }
}

#[derive(HasField, Default)]
pub struct TestApp {
    pub log_lines: RefCell<Vec<String>>,
}

delegate_components! {
    TestApp {
        namespace DefaultNamespace;

        @cgp.core.log.logger: RecordLog,
        @cgp.core.log.filter: EnableLog,
    }
}
```

The test calls the `serve` of the [overview](./index.md#example) and compares the field:

```rust
#[test]
fn serving_is_logged() {
    let app = TestApp::default();
    app.serve(8080);

    assert_eq!(
        *app.log_lines.borrow(),
        ["LevelDebug opening the socket", "LevelInfo listening"]
    );
}
```

Each test has lines of its own, also when several run at the same time.

## Forms

```rust
#[cgp_component(LoggerWithContext)]
#[prefix(@cgp.core.log.logger in DefaultNamespace)]
pub trait CanLogWithContext<Level, Detail> {
    fn log_with_context(&self, level: Level, detail: Detail);
}
```

The trait is in the prelude. The provider trait `LoggerWithContext` and the key
`LoggerWithContextComponent` are in `cgp::core::log`. The parameters and the
[wiring](./can_log.md#the-wiring) are those of `CanLog`, which has the same path.

`RecordLog` implements only this component. A function without a receiver that runs on `TestApp`
needs `CanLog`, and the compiler rejects the call. A logger that does not read the context
implements `Logger` instead, and serves both with [`LogWithoutContext`](./log_without_context.md).

Source:
[`components.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-log/src/components.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
