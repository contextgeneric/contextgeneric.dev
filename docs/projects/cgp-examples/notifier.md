---
title: 'Let a configuration file choose the notifier'
sidebar_label: 'notifier'
sidebar_position: 1
description: 'A Rust example that sends notifications by email or Slack: one application type per channel, or one application that holds its notifier in a field.'
---

# Let a configuration file choose the notifier

A service sends its notifications by email or by Slack, and a configuration file says which. This
program is `notifier`, one of the [cgp-examples](./index.md) crates, built with [Context-Generic
Programming](/docs/) (CGP). Its pluggable trait implementations are normally chosen when a program
is compiled, and the crate shows this beside a choice that is made while the program runs.

:::tip

### New to CGP?

The tutorial [Choose an Implementation from a Configuration
File](/docs/tutorials/configuration-file) builds a program like this one from an empty project.
[Choosing a provider at runtime](/docs/concepts/runtime-choice) explains the idea. This page can be
read without either.

:::

## The problem

Each channel needs something of its own. The email channel has to know a mail relay, and refuses a
recipient without an `@`. The Slack channel has to know a channel name. An operator should be able
to switch between the two in a file, and a test should be able to see what was sent without sending
it.

### Without CGP

A `dyn Trait` in a field solves this in plain Rust, and is often all that is needed. Each channel is
then a struct that holds its own settings, which the code that reads the configuration has to put
there. A program that is built for one channel uses the same trait object, or a type parameter that
its other types repeat. This crate keeps the settings in the application, and writes each channel
once for both kinds of program.

## Run it

From the root of the [cgp-examples repository](https://github.com/contextgeneric/cgp-examples):

```sh
cargo test -p cgp-example-notifier
```

The crate has five tests, and all of them pass:

```text
test a_new_value_in_the_field_changes_later_calls ... ok
test an_application_of_one_channel_uses_it ... ok
test an_error_passes_through_the_trait_object ... ok
test the_configuration_chooses_the_channel ... ok
test a_test_reads_what_the_application_sent ... ok
```

No message leaves your machine. Each channel returns a line that describes what it would send, such
as `email via smtp.example.com to ada@example.com: deployed`.

## The two channels

Sending is a **component**, a trait that can have several implementations to choose from:

```rust
#[cgp_component(Notifier)]
#[derive_dyn]
#[use_type(HasErrorType.Error)]
pub trait CanNotify {
    fn notify(&self, recipient: &str, message: &str) -> Result<String, Error>;
}
```

`CanNotify` is the trait that the program calls. Each implementation is a **provider**, which has a
name and is written for `Notifier`. This is the one for email:

```rust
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
```

The [`#[implicit]`](/docs/reference/attributes/implicit) argument comes from a field of the
application, so a caller passes only the recipient and the message.
[`#[handle_error]`](/docs/reference/attributes/handle_error) provides `raise_error!`, which turns a
message into the error type of the application. `NotifyBySlack` has the same form. It reads
`slack_channel`, and never fails.

## One application for each channel

`EmailApp` always sends by email. It is a **context**, a type that stands for the application and
holds its choices:

```rust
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
```

The table is its **wiring**. The first entry chooses `anyhow` for errors, and the second one the
provider. `EmailApp` has no `slack_channel`, since nothing in it needs one. `SlackApp` is its
counterpart for the other channel.

Calls of `notify` on these two types are direct calls. But the channel is now part of the type. A
program that reads it from a file would have to choose between two types.

## One application for both

`App` has the settings of both channels, and a field with the notifier that is in use:

```rust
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

`DynNotifier` comes from the attribute [`#[derive_dyn]`](/docs/reference/attributes/derive_dyn) on
the component. It is a version of the trait that works with `dyn`. The entry
[`UseDyn<Symbol!("notifier")>`](/docs/reference/providers/use_dyn) sends each call to whatever the
field `notifier` holds.

A provider such as `NotifyByEmail` is only a name, and a field needs a value.
[`AsDyn`](/docs/reference/providers/as_dyn) makes one from the name:

```rust
pub fn notifier_from_config(kind: &str) -> Option<Arc<dyn DynNotifier<App> + Send + Sync>> {
    match kind {
        "email" => Some(Arc::new(AsDyn::<NotifyByEmail>::new())),
        "slack" => Some(Arc::new(AsDyn::<NotifyBySlack>::new())),
        _ => None,
    }
}
```

Both providers are the same code as before. They still read their settings from the application,
here from `App`. A new value in the field changes the channel for later calls, as a service needs
when it reads its configuration again.

## Checking both channels

The entry for `App` does not name the two providers, so a check of this entry says nothing about
them. The crate therefore has a second check, which does name them:

```rust
check_components! {
    #[check_trait(CheckSelectableNotifiers)]
    #[check_providers(NotifyByEmail, NotifyBySlack)]
    App {
        NotifierComponent,
    }
}
```

If `App` lacked a setting of one of them, the program would not compile. This holds even for a
channel that no configuration file names.

## A notifier for the test

The test stores a notifier of its own in the field. It needs a list, and a provider has no state. So
the test implements `DynNotifier` for an ordinary struct:

```rust
#[derive(Default)]
struct RecordingNotifier {
    sent: Mutex<Vec<(String, String)>>,
}

impl<Context: HasErrorType> DynNotifier<Context> for RecordingNotifier {
    fn notify(
        &self,
        _context: &Context,
        recipient: &str,
        message: &str,
    ) -> Result<String, Context::Error> {
        self.sent
            .lock()
            .unwrap()
            .push((recipient.to_owned(), message.to_owned()));

        Ok("recorded".to_owned())
    }
}
```

After `app.notify("ada", "deployed")`, the list holds the recipient and the message. The test uses
the real `App`, with another value in one field.

## Try a change

In `notifier/src/contexts/email_app.rs`, wire `EmailApp` to `NotifyBySlack` in place of
`NotifyByEmail`, in the table and in the `use` line. Then run
[`cargo cgp check`](/docs/tooling/cargo-cgp/check):

```text
error[E0277]: [CGP-E001] missing field `slack_channel` on `EmailApp`
```

`cargo cgp check` leads with the root cause for the classes it recognizes. Here, the application
lacks the setting that its new channel reads. Add the field `pub slack_channel: String`, and the
library compiles.

## The pattern

The crate shows **a provider chosen at runtime**. A provider is written once, and each application
decides whether to fix it in the wiring or to take it from a field. Use the field where a
configuration file, an operator, or a test decides. Where each program has one channel, name the
provider in the table.

The program contains every provider that it can choose, and `App` needs the settings of all of them.
Each call also goes through a vtable, as with any `dyn Trait`.

## Where to go next

- [`payment-import`](./payment-import.md): the next example, whose errors and log lines name the
  batch that the program works on.
- [Choosing a provider at runtime](/docs/concepts/runtime-choice): why a provider needs a value
  form, and what the two checks cover.
- [Runtime choice](/docs/reference/runtime-choice): the rules for the component, also for `async`
  methods.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the project's source. See [How AI is used in this
project](/docs/ai/disclaimer#documentation-and-reference-pages).*
