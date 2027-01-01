---
title: 'Choose an implementation at runtime'
description: 'How a configuration file or a test picks the implementation behind a CGP component: #[derive_dyn], UseDyn, and AsDyn, with one program.'
sidebar_label: 'Overview'
sidebar_position: 0
---

# Runtime choice

In [Context-Generic Programming (CGP)](/docs/), a [context](/docs/reference/glossary#context)
normally names the [provider](/docs/reference/glossary#provider) of each component when the program
is compiled. The constructs on this page let it choose one while the program runs.

## Example

A service sends notifications by email or by Slack, and its configuration file says which. The
component that sends them takes one more attribute, `#[derive_dyn]`:

```rust
#[cgp_component(Notifier)]
#[derive_dyn]
#[use_type(HasErrorType.Error)]
pub trait CanNotify {
    fn notify(&self, recipient: &str, message: &str) -> Result<String, Error>;
}
```

The attribute generates a second trait, `DynNotifier`. The application holds a value of it in a
field, and wires the component to that field with `UseDyn`:

```rust
use std::sync::Arc;

use cgp::core::component::{AsDyn, UseDyn};
use cgp_error_anyhow::UseAnyhowError;

#[derive(HasField)]
pub struct App {
    pub smtp_relay: String,
    pub slack_channel: String,
    pub notifier: Arc<dyn DynNotifier<App> + Send + Sync>,
}

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        NotifierComponent: UseDyn<Symbol!("notifier")>,
    }
}
```

The entry for errors chooses `anyhow`, through the crate `cgp-error-anyhow`, and has no part in the
choice of the notifier. `NotifyByEmail` and `NotifyBySlack` are ordinary providers, written with
[`#[cgp_impl]`](../components/cgp_impl.md). `AsDyn` turns the one that the configuration names into
the value for the field:

```rust
pub fn notifier_from_config(kind: &str) -> Option<Arc<dyn DynNotifier<App> + Send + Sync>> {
    match kind {
        "email" => Some(Arc::new(AsDyn::<NotifyByEmail>::new())),
        "slack" => Some(Arc::new(AsDyn::<NotifyBySlack>::new())),
        _ => None,
    }
}
```

An `App` built with the value for `"email"` sends each `app.notify(..)` by email. The code that
makes the call is the same as with any other wiring. The tutorial [Choose an Implementation from a
Configuration File](/docs/tutorials/configuration-file) builds the whole program step by step.

## A provider as a value

`NotifyByEmail` is a struct without data. The wiring table names it, and the compiler finds its code
from that name. The running program never creates a value of it. Its methods do not even have a
`self`: they take the context in its place.

A configuration file is read only when the program runs, so the choice has to be stored in the
program. A field can store only a value, and `AsDyn<NotifyByEmail>` is a value that stands for the
provider. Its methods have a `&self`, as a [trait object](/docs/reference/glossary#trait-object)
needs, and pass each call on to `NotifyByEmail` with the context.

Only the step from the field to the provider happens while the program runs. `NotifyByEmail` still
reads `smtp_relay` from `App` and raises its errors in the error type of `App`. The compiler checks
both, as in any other wiring. [Choosing a provider at runtime](/docs/concepts/runtime-choice)
explains the design, and follows one call through it.

## When to use it

Use these constructs when the same program has to run with either implementation:

- **A configuration file or a command-line option** names the implementation.
- **A test** replaces the implementation with [a type of its
  own](./derive_dyn.md#a-type-of-your-own) that records the calls.
- **A running service** changes the implementation, by a new value in the field.

Name the provider in the wiring when each application has only one, as in
`NotifierComponent: NotifyByEmail`. The application then needs only the fields of this one provider,
and each call is direct. You can start this way and add `#[derive_dyn]` later. The attribute leaves
the component and its providers as they are.

Two other choices look similar and have constructs of their own. To choose by the *type* of a value,
use the [`open`
statement](../wiring/delegate_components.md#choosing-a-provider-per-type-the-open-statement), which
decides while the program is compiled. To choose by the current variant of an enum, see [enum
dispatch](../enum-dispatch/index.md).

## Rules for the group

- **Import `UseDyn` and `AsDyn`** from `cgp::core::component`, as in the example. The attribute
  needs no import of its own.
- **The choice is among the providers that the program names.** `notifier_from_config` lists them.
  To add another, change the function and build the program again.
- **The context has to satisfy each provider that it may hold.** `App` has the settings for email
  and for Slack, also where only one is used.
- **Each call of the component goes through a [vtable](/docs/reference/glossary#vtable),** as a call
  of any `dyn Trait` does. The other components of the context keep their direct calls.
- **Check the providers as well as the field.** A plain check of the component sees only that the
  field holds a `DynNotifier<App>`. A second check with
  [`#[check_providers]`](../checking/check_components.md) names the providers that the configuration
  can choose. The error for a missing setting then names the field:

  ```rust
  check_components! {
      App {
          NotifierComponent,
      }
  }

  check_components! {
      #[check_trait(CheckSelectableNotifiers)]
      #[check_providers(NotifyByEmail, NotifyBySlack)]
      App {
          NotifierComponent,
      }
  }
  ```

## The constructs

| Construct | What it does |
| --- | --- |
| [`#[derive_dyn]`](./derive_dyn.md) | Generates the trait of the stored values, such as `DynNotifier` |
| [`UseDyn`](./use_dyn.md) | Wires a component to the field that holds the value |
| [`AsDyn`](./as_dyn.md) | Turns a provider into such a value |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
