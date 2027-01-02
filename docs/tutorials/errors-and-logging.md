---
title: 'Handle Errors and Log with anyhow and tracing'
sidebar_label: 'Handle Errors and Log'
sidebar_position: 4
description: 'A Rust tutorial: a small program that raises errors, adds context to them, and logs, with anyhow and tracing named once in the wiring of the application.'
---

# Handle Errors and Log with anyhow and tracing

Most programs that read input need the same two things: an error that says what was wrong, and a log
of what happened. With [Context-Generic Programming](/docs/) (CGP), a function does both in code
that reads like `anyhow` and `tracing`, and the application names the two libraries once.

In this tutorial, we will build a working program that checks a network address such as
`localhost:8080`, and link out to the details as we go. By the end, it will print errors with their
causes, and log through `tracing`. The tutorial assumes that you know Rust and have used `Result`
and `?`. It assumes no CGP, and the [Hello World tutorial](/docs/tutorials/hello) is a shorter first
look.

## Set up the project

Start a new project, and add `cgp`, `anyhow`, and the crate that connects the two:

```bash
cargo new check-address
cd check-address
cargo add cgp anyhow cgp-error-anyhow
```

The program fits in `src/main.rs`. We start it with these imports:

```rust title="src/main.rs"
use std::num::ParseIntError;

use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;
```

## Raise an error

The first function turns text into a port. It fails for an empty text, and for a text that is not a
number:

```rust
#[cgp_fn]
#[handle_error]
pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    if raw.is_empty() {
        return Err(raise_error!("no port given"));
    }

    raw.parse().raise_error::<ParseIntError>()
}
```

`#[cgp_fn]` makes a method of the function, and `&self` is the application that calls it.
`#[handle_error]` provides the two calls that create errors:

- `raise_error!("..")` makes an error from a message, as `anyhow!("..")` does.
- `.raise_error::<ParseIntError>()` turns the error of `parse` into ours. We name the type of that
  error, because the attribute cannot see it.

`Error` stands for the error type of the application, so we do not import one. The application comes
next. It is a struct that stands for this program, and its table says which libraries it uses:

```rust
pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
    }
}
```

The line `namespace DefaultNamespace;` lets us wire the parts of CGP by a path. The entry below it
chooses `anyhow` for everything under `@cgp.core.error`. Rust reads the table while it compiles the
program, so nothing is looked up when the program runs.

Now `main` can call the function. It returns an ordinary `anyhow::Result`:

```rust
fn main() -> anyhow::Result<()> {
    let raw = std::env::args().nth(1).unwrap_or_default();

    let port = App.parse_port(&raw)?;
    println!("port: {port}");

    Ok(())
}
```

Run it with a good port and with a bad one:

```text
$ cargo run -q -- 8080
port: 8080
$ cargo run -q -- 80a
Error: invalid digit found in string
```

## Say what was wrong

The second message is true, and of little help. It does not say which text was wrong, because the
error of `parse` does not contain it. Our function has the text, so it can add a message. Replace
its last line:

```rust
    raw.parse()
        .raise_and_wrap_error::<ParseIntError>("invalid port {raw:?}")
```

The text in the quotes works as in `format!`, and is put together only after a failure. The original
error stays behind it, as its cause:

```text
$ cargo run -q -- 80a
Error: invalid port "80a"

Caused by:
    invalid digit found in string
```

## Pass an error on

The program should accept a whole address. A second function splits it, and calls the first one for
the port:

```rust
#[cgp_fn]
#[uses(ParsePort)]
#[handle_error]
pub fn parse_address(&self, raw: &str) -> Result<(String, u16), Error> {
    let Some((host, port)) = raw.rsplit_once(':') else {
        return Err(raise_error!("expected host:port, found {raw:?}"));
    };

    let port = self.parse_port(port).wrap_error("in the address {raw:?}")?;

    Ok((host.to_owned(), port))
}
```

`#[uses(ParsePort)]` says that this function calls `parse_port`. The name is that of the function,
written as a type. Both functions run on the same application, so they have the same `Error`, and
`?` passes it on without a conversion. On the way, `.wrap_error(..)` adds the whole address.

In `main`, call the new function in place of the old one:

```rust
    let (host, port) = App.parse_address(&raw)?;
    println!("host: {host}, port: {port}");
```

Each function has now added its part to the error:

```text
$ cargo run -q -- localhost:80a
Error: in the address "localhost:80a"

Caused by:
    0: invalid port "80a"
    1: invalid digit found in string
```

Notice that the table of `App` has not changed. Its one entry serves every function that fails.

## Log a line

Next, the program should log each address that it has accepted. Logging has an attribute of its own,
`#[handle_log]`, which provides `log_info!` and a macro for each other level. Add the attribute and
one line to `parse_address`:

```rust
#[cgp_fn]
#[uses(ParsePort)]
#[handle_error]
#[handle_log]
pub fn parse_address(&self, raw: &str) -> Result<(String, u16), Error> {
    let Some((host, port)) = raw.rsplit_once(':') else {
        return Err(raise_error!("expected host:port, found {raw:?}"));
    };

    let port = self.parse_port(port).wrap_error("in the address {raw:?}")?;
    log_info!(%host, port = port; "parsed the address");

    Ok((host.to_owned(), port))
}
```

The fields stand before the semicolon, and the message after it. `%host` records the field with its
`Display` text, as in `tracing`.

The program does not compile yet. The function now logs, but the table does not say where the lines
go. The compiler checks the table only when something uses it, so it reports the mistake at the call
in `main`, and not at the table. Its own message starts like this:

```text
error[E0599]: the method `parse_address` exists for struct `App`, but its trait bounds were not satisfied
```

[`cargo cgp check`](/docs/tooling/cargo-cgp/check) names what is missing. It is a tool that you
[install](/docs/tooling/cargo-cgp/installation) once, and run in place of `cargo check`:

```text
error[E0599]: [CGP-E003] missing wiring for `@cgp.core.log.filter.LogFilterComponent.LevelInfo` and `@cgp.core.log.logger.LoggerWithContextComponent.LevelInfo.LogEvent<'_>` on `App`
```

Both paths start with `@cgp.core.log`, so one entry for this path provides them. The provider for
`tracing` is in a crate of its own. Add it, with the crate that will print the lines:

```bash
cargo add cgp-log-tracing tracing-subscriber
```

Then import the provider, and add the entry to the table:

```rust
use cgp_log_tracing::LogToTracingComponents;
```

```rust
delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.core.log: LogToTracingComponents,
    }
}
```

Like any program with `tracing`, ours also needs a subscriber, which prints the lines. Put it at the
start of `main`. We leave the time out, to keep the output short:

```rust
fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().without_time().init();

    let raw = std::env::args().nth(1).unwrap_or_default();

    let (host, port) = App.parse_address(&raw)?;
    println!("host: {host}, port: {port}");

    Ok(())
}
```

The program compiles again, and logs:

```text
$ cargo run -q -- localhost:8080
 INFO check_address: parsed the address host=localhost port=8080
host: localhost, port: 8080
```

## Log from another function

The entry for `tracing` serves every function and every level, as the one for `anyhow` does for
errors. To see this, let `parse_port` warn about the low ports, which a program often needs extra
rights to open:

```rust
#[cgp_fn]
#[handle_error]
#[handle_log]
pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    if raw.is_empty() {
        return Err(raise_error!("no port given"));
    }

    let port = raw
        .parse()
        .raise_and_wrap_error::<ParseIntError>("invalid port {raw:?}")?;

    if port < 1024 {
        log_warn!(port = port; "a port below 1024 often needs extra rights");
    }

    Ok(port)
}
```

Neither the table nor `parse_address` changes:

```text
$ cargo run -q -- localhost:80
 WARN check_address: a port below 1024 often needs extra rights port=80
 INFO check_address: parsed the address host=localhost port=80
host: localhost, port: 80
```

Look through the two functions once more. They raise, wrap, and log, and neither names `anyhow` or
`tracing`. Only the table of `App` does, in one line for each. New functions need the two
attributes. They need no further wiring, as long as they raise messages and errors with the standard
`Error` trait.

## Where to go next

- **Look up a form:** the reference on [error handling](/docs/reference/error-handling) and on
  [logging](/docs/reference/logging) has every call and every provider.
- **Give your application data:** [Swap a Storage Backend per
  Application](/docs/tutorials/storage-backend) has an application with fields, and a test that
  replaces one of its parts.
- **Read a larger program:** [`payment-import`](/docs/projects/cgp-examples/payment-import) adds a
  value of the application to each message and each log line.
- **Read more errors of the wiring:** [Checking and
  debugging](/docs/tutorials/area-calculation/checking) repairs one mistake with three tools.
- **Use another library:** [cgp-crates](/docs/projects/cgp-crates) has the crates for `eyre`, `log`,
  `slog`, and others. [Modular error handling](/docs/concepts/modular-error-handling) gives the same
  function an error type of your own.

---

*This page was written by an AI agent from the CGP knowledge base. Its examples were verified by
compiling them. See [How AI is used in this
project](/docs/ai/disclaimer#documentation-and-reference-pages).*
