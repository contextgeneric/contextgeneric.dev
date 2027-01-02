---
title: 'HasRuntime — the runtime of a context'
description: 'The CGP getter for the object that gives an application its clock, timers, or spawner, so that a test can replace it: example, wiring, and forms.'
sidebar_label: 'HasRuntime'
sidebar_position: 14
slug: /reference/components/has_runtime
---

# `HasRuntime`

`HasRuntime` gives generic code the runtime of its context, in [Context-Generic Programming
(CGP)](/docs/). A runtime is an object for what a program needs from its surroundings, such as a
clock, timers, or a way to spawn [tasks](./runner.md). Here it is a clock:

```rust
use std::time::{SystemTime, UNIX_EPOCH};

use cgp::core::component::UseFields;
use cgp::extra::runtime::{
    HasRuntime, HasRuntimeType, RuntimeGetterComponent, runtime_type_provider,
};
use cgp::prelude::*;

pub trait Clock {
    fn unix_time(&self) -> u64;
}

#[cgp_fn]
#[uses(HasRuntime)]
#[use_type(HasRuntimeType.Runtime)]
pub fn is_expired(&self, deadline: u64) -> bool
where
    Runtime: Clock,
{
    self.runtime().unix_time() > deadline
}

pub struct SystemRuntime;

impl Clock for SystemRuntime {
    fn unix_time(&self) -> u64 {
        SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_secs())
    }
}

#[derive(HasField)]
pub struct App {
    pub runtime: SystemRuntime,
}

delegate_components! {
    App {
        namespace DefaultNamespace;
        type @cgp.extra.runtime.runtime_type_provider::Runtime = SystemRuntime;

        @cgp.extra.runtime.RuntimeGetterComponent: UseFields,
    }
}
```

A test uses another context, whose runtime has a fixed time. `is_expired` stays the same.

CGP does not say what a runtime can do. `Clock` is a trait of the program, and the `where` clause
asks for it.

## Forms

```rust
#[cgp_getter]
#[prefix(@cgp.extra.runtime in DefaultNamespace)]
#[use_type(HasRuntimeType.Runtime)]
pub trait HasRuntime {
    fn runtime(&self) -> &Runtime;
}
```

Import the trait and the key `RuntimeGetterComponent` from `cgp::extra::runtime`. A context needs
the [type of its runtime](./has_runtime_type.md) as well. It can supply the value in these ways:

- **From a field called `runtime`,** with [`UseFields`](../../fields/use_fields.md), as above.
- **From another field,** with [`UseField`](../../fields/use_field.md), as
  `UseField<Symbol!("executor")>`.
- **By a direct impl** of `HasRuntime`, which works with and without the namespace.

Without `DefaultNamespace`, the table names the key alone, as `RuntimeGetterComponent: UseFields`.

Source:
[`has_runtime.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-runtime/src/traits/has_runtime.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
