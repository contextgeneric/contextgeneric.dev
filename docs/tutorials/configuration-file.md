---
title: 'Choose an Implementation from a Configuration File'
sidebar_label: 'Choose from a Config File'
sidebar_position: 5
description: 'A Rust tutorial: a program that sends notifications by email or by Slack, as its configuration file says, and a test that records what was sent.'
---

# Choose an Implementation from a Configuration File

A service sends its notifications by email in one installation, and by Slack in another. Both run
the same program, so a configuration file has to say which. [Context-Generic Programming](/docs/)
(CGP) enables pluggable trait implementations in Rust. An application normally picks them when it is
compiled, and it can also leave one of them to a value that it holds.

In this tutorial, we will build such a program, and link out to the details as we go. By the end, a
line in a file will choose the channel, and a test will read what the program has sent. The tutorial
assumes that you know Rust and have met `dyn Trait`. It assumes no CGP, and the [Hello World
tutorial](/docs/tutorials/hello) is a shorter first look.

## Set up the project

Start a new project, and add `cgp`, `anyhow` for errors, and the crate that connects the two:

```bash
cargo new notify
cd notify
cargo add cgp anyhow cgp-error-anyhow
```

The program fits in `src/main.rs`. We start it with these imports:

```rust title="src/main.rs"
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;
```

## Write the two channels

Sending a notification is one operation with two implementations. In CGP, such an operation is a
**component**, which is a trait with one more attribute:

```rust
#[cgp_component(Notifier)]
#[use_type(HasErrorType.Error)]
pub trait CanNotify {
    fn notify(&self, recipient: &str, message: &str) -> Result<String, Error>;
}
```

The program calls `CanNotify`, and an implementation is written for `Notifier`. The second attribute
lets us write `Error` for the error type of the application, which we choose below.

Each implementation is a **provider**, and has a name. To keep the program runnable anywhere, ours
send nothing, and return a line that describes the message:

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

An argument with `#[implicit]` is read from a field of the application. So the email provider needs
a field `smtp_relay`, and the other one a `slack_channel`. `raise_error!` makes an error from a
message, as `anyhow!` does.

The rest of the program should work with either channel. This function requires only an application
that can notify:

```rust
#[cgp_fn]
#[uses(CanNotify)]
#[use_type(HasErrorType.Error)]
pub fn announce_release(&self, recipient: &str, version: &str) -> Result<String, Error> {
    self.notify(recipient, &format!("version {version} is out"))
}
```

Now the application itself. `App` is a struct that stands for this program. It has the settings as
fields, and its table says which implementations it uses:

```rust
#[derive(HasField)]
pub struct App {
    pub smtp_relay: String,
    pub slack_channel: String,
}

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        NotifierComponent: NotifyByEmail,
    }
}
```

The first entry chooses `anyhow` for errors, and the second one the email provider for
notifications. `main` takes the recipient from the command line:

```rust
fn main() -> anyhow::Result<()> {
    let recipient = std::env::args().nth(1).unwrap_or_default();

    let app = App {
        smtp_relay: "smtp.example.com".to_owned(),
        slack_channel: "#ops".to_owned(),
    };

    println!("{}", app.announce_release(&recipient, "1.4")?);

    Ok(())
}
```

The program sends by email, and refuses a name that is no address:

```text
$ cargo run -q -- ada@example.com
email via smtp.example.com to ada@example.com: version 1.4 is out
$ cargo run -q -- ada
Error: `ada` is not an email address
```

With `NotifierComponent: NotifyBySlack` in the table, the same program would use Slack. For two
programs that each have a fixed channel, this is all that you need.

## Read the file

The settings belong in a file. We use TOML, and two more crates to read it:

```bash
cargo add toml
cargo add serde --features derive
```

Put this file beside `Cargo.toml`. Its first line names the channel:

```toml title="notify.toml"
notifier = "slack"
smtp_relay = "smtp.example.com"
slack_channel = "#ops"
```

A struct with the same fields receives it, and `main` builds the application from that:

```rust
#[derive(serde::Deserialize)]
pub struct Config {
    pub notifier: String,
    pub smtp_relay: String,
    pub slack_channel: String,
}
```

```rust
fn main() -> anyhow::Result<()> {
    let recipient = std::env::args().nth(1).unwrap_or_default();
    let config: Config = toml::from_str(&std::fs::read_to_string("notify.toml")?)?;

    let app = App {
        smtp_relay: config.smtp_relay,
        slack_channel: config.slack_channel,
    };

    println!("{}", app.announce_release(&recipient, "1.4")?);

    Ok(())
}
```

The file says `slack`, and the program still sends an email:

```text
$ cargo run -q -- ada@example.com
email via smtp.example.com to ada@example.com: version 1.4 is out
```

Nothing uses the field `notifier` of the configuration yet, and we cannot use it in the table. Rust
reads the table while it compiles the program. The file is read later, when the program runs.

## Let the file choose

The application therefore needs to hold its notifier as a value. Two changes make this possible. The
first one is an attribute on the component, `#[derive_dyn]`:

```rust
#[cgp_component(Notifier)]
#[derive_dyn]
#[use_type(HasErrorType.Error)]
pub trait CanNotify {
    fn notify(&self, recipient: &str, message: &str) -> Result<String, Error>;
}
```

It generates a second trait, `DynNotifier`, that works with `dyn`. The second change is in the
application. `App` gets a field with such a value, and the table points to this field:

```rust
use std::sync::Arc;

use cgp::core::component::{AsDyn, UseDyn};
```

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

`UseDyn<Symbol!("notifier")>` means: call whatever the field `notifier` holds. The `Arc` with
`Send + Sync` lets threads share the application, as in a server.

The last step makes this value from the name in the file. `AsDyn` turns a provider into one:

```rust
pub fn notifier_from_config(
    kind: &str,
) -> anyhow::Result<Arc<dyn DynNotifier<App> + Send + Sync>> {
    match kind {
        "email" => Ok(Arc::new(AsDyn::<NotifyByEmail>::new())),
        "slack" => Ok(Arc::new(AsDyn::<NotifyBySlack>::new())),
        _ => anyhow::bail!("unknown notifier {kind:?}"),
    }
}
```

In `main`, set the new field:

```rust
    let app = App {
        smtp_relay: config.smtp_relay,
        slack_channel: config.slack_channel,
        notifier: notifier_from_config(&config.notifier)?,
    };
```

Now the file decides:

```text
$ cargo run -q -- ada
slack in #ops to @ada: version 1.4 is out
```

Change the first line of `notify.toml` to `notifier = "email"`, and run the program again. Cargo has
nothing to compile, and the channel is another one:

```text
$ cargo run -q -- ada@example.com
email via smtp.example.com to ada@example.com: version 1.4 is out
```

The two providers and `announce_release` are still the code from the first step. Each provider reads
its setting from `App`, and raises its error as an `anyhow::Error`, also when it is called through
the field.

## Record what was sent

A test of `announce_release` should see which message goes out, and to whom. The field helps here as
well, because it takes any type that implements `DynNotifier`. This one keeps a list. Put the test
at the end of `src/main.rs`:

```rust
#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    #[derive(Default)]
    struct RecordingNotifier {
        sent: Mutex<Vec<String>>,
    }

    impl DynNotifier<App> for RecordingNotifier {
        fn notify(&self, _app: &App, recipient: &str, message: &str) -> anyhow::Result<String> {
            self.sent.lock().unwrap().push(format!("{recipient}: {message}"));

            Ok("recorded".to_owned())
        }
    }

    #[test]
    fn announces_the_version() -> anyhow::Result<()> {
        let recorder = Arc::new(RecordingNotifier::default());
        let app = App {
            smtp_relay: String::new(),
            slack_channel: String::new(),
            notifier: recorder.clone(),
        };

        app.announce_release("ada", "1.4")?;

        assert_eq!(*recorder.sent.lock().unwrap(), ["ada: version 1.4 is out"]);

        Ok(())
    }
}
```

The method of `DynNotifier` has one argument more than that of `CanNotify`. It is the application,
which a provider would read its settings from. Our recorder does not need it.

`cargo test` passes. The test uses the same `App` as the program, with another value in one field.

## Check every channel

The table is checked only when something uses it, and with `UseDyn` it no longer names the
providers. CGP's `check_components!` checks a table where it stands. Here we write two checks after
the table. The first one is for the field, and the second one names the providers that the file can
choose:

```rust
check_components! {
    App {
        NotifierComponent,
    }
}

check_components! {
    #[check_trait(CheckChannels)]
    #[check_providers(NotifyByEmail, NotifyBySlack)]
    App {
        NotifierComponent,
    }
}
```

The name `CheckChannels` is free to choose. It only keeps the two checks apart.

To see what the second check finds, delete the field `slack_channel` from `App`, and the lines that
set it. The program no longer compiles, because `NotifyBySlack` needs the field. The compiler's own
message is long, and spells the name of the field letter by letter. It starts like this:

```text
error[E0277]: the trait bound `App: HasField<Symbol<13, Chars<'s', Chars<'l', Chars<'a', _>>>>>` is not satisfied
```

[`cargo cgp check`](/docs/tooling/cargo-cgp/check) names the field directly. It is a tool that you
[install](/docs/tooling/cargo-cgp/installation) once, and run in place of `cargo check`:

```text
error[E0277]: [CGP-E002] missing field `slack_channel` on `App`
```

The error stands at `NotifyBySlack` in the check, so it names the channel too. A second, longer
error follows at `notifier_from_config`, which has the same cause. Without the check, it would be
the only one. Put the field back, and the program compiles.

## Where to go next

- **Understand the design:** [Choosing a provider at runtime](/docs/concepts/runtime-choice)
  explains why a provider needs a value form, and what each call costs.
- **Look up a form:** [Runtime choice](/docs/reference/runtime-choice) in the reference has the
  rules for the component, also for `async` methods.
- **Choose when the program is built:** [Swap a Storage Backend per
  Application](/docs/tutorials/storage-backend) gives the program and its test a type each, with a
  fixed provider.
- **Read a finished crate:** [`notifier`](/docs/projects/cgp-examples/notifier) has an application
  for each channel beside the configured one.
- **Handle more errors, and log:** [Handle Errors and Log](/docs/tutorials/errors-and-logging) says
  more about `#[handle_error]`.

---

*This page was written by an AI agent from the CGP knowledge base. Its examples were verified by
compiling them. See [How AI is used in this
project](/docs/ai/disclaimer#documentation-and-reference-pages).*
