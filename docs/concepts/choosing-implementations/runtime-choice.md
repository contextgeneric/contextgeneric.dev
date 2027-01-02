---
title: 'Pick a provider from a configuration file'
sidebar_label: 'Choosing a provider at runtime'
sidebar_position: 3
slug: /concepts/runtime-choice
description: 'Why a configuration file cannot pick a CGP provider by itself, how a provider becomes a value that a field can hold, and what the compiler still checks.'
---

# Choosing a provider at runtime

A service notifies its operators by email or by Slack, and the configuration file of each
installation says which. In [Context-Generic Programming (CGP)](/docs/), these are two
[providers](/docs/reference/glossary#provider) of one component:

```rust
#[cgp_component(Notifier)]
#[use_type(HasErrorType.Error)]
pub trait CanNotify {
    fn notify(&self, recipient: &str, message: &str) -> Result<String, Error>;
}

#[cgp_impl(new NotifyByEmail)]
#[handle_error]
impl Notifier {
    fn notify(
        &self,
        #[implicit] smtp_relay: &str,
        recipient: &str,
        message: &str,
    ) -> Result<String, Error> {
        if !recipient.contains('@') {
            return Err(raise_error!("`{recipient}` is not an email address"));
        }

        Ok(format!("email via {smtp_relay} to {recipient}: {message}"))
    }
}

#[cgp_impl(new NotifyBySlack)]
#[handle_error]
impl Notifier {
    fn notify(
        &self,
        #[implicit] slack_channel: &str,
        recipient: &str,
        message: &str,
    ) -> Result<String, Error> {
        Ok(format!("slack in {slack_channel} to @{recipient}: {message}"))
    }
}
```

A [wiring](/docs/reference/glossary#wiring) table names one of the two while the program is
compiled. The configuration file is read later, when the program runs, so the table cannot depend on
it.

## One type for each choice

Without anything new, the program can have a [context](/docs/reference/glossary#context) for each
channel. Both contexts here stand for the whole application:

```rust
use cgp_error_anyhow::UseAnyhowError;

#[derive(HasField)]
pub struct EmailApp {
    pub smtp_relay: String,
}

delegate_components! {
    EmailApp {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        NotifierComponent: NotifyByEmail,
    }
}

#[derive(HasField)]
pub struct SlackApp {
    pub slack_channel: String,
}

delegate_components! {
    SlackApp {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        NotifierComponent: NotifyBySlack,
    }
}
```

This is a good design for two programs that each have a fixed channel. Each has only the settings
that it uses, and every call is direct.

It is less convenient for one program that reads the channel from a file. Such a program matches on
the name once, and starts everything else with another type in each arm. The types also multiply.
With two notifiers and two storage services, there are already four contexts.

## One type for every choice

The program needs one context that can use either provider. For this, the component gets one more
attribute, [`#[derive_dyn]`](/docs/reference/attributes/derive_dyn). The trait and the two providers
stay as they are:

```rust
#[cgp_component(Notifier)]
#[derive_dyn]
#[use_type(HasErrorType.Error)]
pub trait CanNotify {
    fn notify(&self, recipient: &str, message: &str) -> Result<String, Error>;
}
```

The attribute generates a trait `DynNotifier<Context>`, which works as a [trait
object](/docs/reference/glossary#trait-object). The application holds such an object in a field, and
[`UseDyn`](/docs/reference/providers/use_dyn) wires the component to that field:

```rust
use std::sync::Arc;

use cgp::core::component::{AsDyn, UseDyn};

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

pub fn notifier_from_config(kind: &str) -> Option<Arc<dyn DynNotifier<App> + Send + Sync>> {
    match kind {
        "email" => Some(Arc::new(AsDyn::<NotifyByEmail>::new())),
        "slack" => Some(Arc::new(AsDyn::<NotifyBySlack>::new())),
        _ => None,
    }
}
```

The program still matches on the name once. The match now returns a value for the field, and the
rest of the program has a single type. The tutorial [Choose an Implementation from a Configuration
File](/docs/tutorials/configuration-file) builds such a program, with its file.

Code that sends a notification does not change either. This function runs on `EmailApp`, on
`SlackApp`, and on `App`:

```rust
#[cgp_fn]
#[uses(CanNotify)]
#[use_type(HasErrorType.Error)]
pub fn announce_release(&self, recipient: &str, version: &str) -> Result<String, Error> {
    self.notify(recipient, &format!("version {version} is out"))
}
```

## Why a provider needs a value form

`NotifyByEmail` is a struct without data, and the running program never creates one. The wiring
table names the type, and the compiler finds the code from the name. Its methods have no `self` of
their own, because `&self` in the provider means the context.

A field can hold only a value, and a trait object needs methods with a `self`. So a provider cannot
go into a field as it is. [`AsDyn<NotifyByEmail>`](/docs/reference/providers/as_dyn) is a value that
stands for the provider. Its methods take a `&self`, which holds nothing, and the context as a
second argument. They call `NotifyByEmail` with that context. `UseDyn` is the other half: a provider
that reads the field and calls the value in it.

A call of `app.notify(..)` therefore goes from the table to `UseDyn`, from there to the value in
`notifier`, and then to `NotifyByEmail`. Only the step to the value is decided while the program
runs. The provider behind it finds its own dependencies at compile time, as with any other wiring.
`NotifyByEmail` reads `smtp_relay` from `App`, and creates its error in the error type that `App`
has chosen.

This is the difference from a field of an ordinary type such as `Box<dyn Notify>`. There, each
implementation has to hold its own settings or get them as arguments, and the trait fixes one error
type for all of them.

## A notifier with state

The value in the field does not have to come from a provider. A type of your own can implement
`DynNotifier` as well, and it can hold data, which a provider cannot. A test uses this to record
what the program sends:

```rust
use std::sync::Mutex;

#[derive(Default)]
pub struct RecordingNotifier {
    pub sent: Mutex<Vec<String>>,
}

impl<Context: HasErrorType> DynNotifier<Context> for RecordingNotifier {
    fn notify(
        &self,
        _context: &Context,
        recipient: &str,
        message: &str,
    ) -> Result<String, Context::Error> {
        self.sent.lock().unwrap().push(format!("{recipient}: {message}"));

        Ok("recorded".to_owned())
    }
}
```

The test builds an ordinary `App` with this notifier, and reads `sent` afterwards. It needs no
context of its own.

## What the compiler still checks

With `UseDyn` in the table, the wiring no longer says which providers the program uses. A
[check](../core-ideas/check-traits.md) of the component therefore verifies only that the field
exists and holds a `DynNotifier<App>`. A second check names the providers that the configuration can
choose:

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

If `App` had no field `slack_channel`, [`cargo cgp check`](/docs/tooling/cargo-cgp/check) would
report it at the line of `NotifyBySlack`:

```text
error[E0277]: [CGP-E002] missing field `slack_channel` on `App`
```

The program would not compile without the second check either, because `AsDyn::<NotifyBySlack>` is a
`DynNotifier<App>` only if `App` has what the provider needs. The error would then be in
`notifier_from_config`, and harder to read.

## The limits of the choice

- **The program contains every provider that it can choose.** `notifier_from_config` names them all.
  A new one needs a new build, so the file cannot load a plugin.
- **The context has the settings of all of them.** `App` has a `slack_channel` also where an
  installation sends only email.
- **Each call of this component goes through a [vtable](/docs/reference/glossary#vtable),** as a
  call of any `dyn Trait` does. The other components of `App` keep their direct calls, and so do the
  calls that a provider makes.
- **The trait has to work as a trait object.** Its methods take `&self`, and have no type parameters
  of their own. [The reference](/docs/reference/attributes/derive_dyn) has the full list, and the
  way to write an `async` method.

## Where to go next

- [Runtime choice](/docs/reference/runtime-choice) in the reference says when to use these
  constructs, and has a page for each of them.
- [Dispatching](./dispatching.md) is about a choice by the value that a call receives, such as the
  current variant of an enum.
- [Modularity Hierarchy](./modularity-hierarchy.md) compares the ways to choose an implementation.
- *In practice:* [`notifier`](/docs/projects/cgp-examples/notifier) is this program as a crate, with
  a test that records what was sent.
- *Comparison:* [Dynamic dispatch](/docs/comparisons/dynamic-dispatch) sets CGP beside the method
  lookup of dynamic languages.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
