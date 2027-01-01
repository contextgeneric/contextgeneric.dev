---
title: '#[handle_log] — log from a function'
description: 'The attribute that gives CGP functions, providers, and modules the macros log_info! and its siblings, with their fields, levels, and expansion.'
sidebar_label: '#[handle_log]'
sidebar_position: 1
slug: /reference/attributes/handle_log
---

# `#[handle_log]`

`#[handle_log]` is an attribute of [Context-Generic Programming (CGP)](/docs/) for a function that
logs. Its body can then use `log_info!` and the other macros of this page, and the context decides
[where the lines go](./index.md).

```rust
use cgp::prelude::*;

#[cgp_fn]
#[handle_log]
pub fn handle_request(&self, path: &str, status: u16) {
    log_info!(path = path, status = status; "request done");

    if status >= 500 {
        log_error!("the server failed on {path}");
    }
}
```

The [overview](./index.md#example) sends the lines to `tracing` with one wiring entry.

## Forms

Write `#[handle_log]` without arguments, once, below [`#[cgp_fn]`](../functions/cgp_fn.md),
[`#[cgp_impl]`](../components/cgp_impl.md), or [`#[cgp_module]`](../functions/cgp_module.md). It can
stand beside [`#[handle_error]`](../error-handling/handle_error.md), in either order. The macros
that define a trait, such as `#[cgp_component]`, reject the attribute, because their methods have no
body.

### The macros

Each macro has its level in its name:

- **`log_trace!`, `log_debug!`, `log_info!`, `log_warn!`, and `log_error!`** log at a fixed level.
- **`log_any_level!(level, ..)`** logs at [a level that is a value](#a-level-chosen-at-runtime).

The macros exist only inside a function with the attribute. A macro that is named by a path, such as
`tracing::info!`, keeps its own meaning there.

### The parts of a call

A call can have a target, fields, and a message, in this order:

```rust
log_info!(target: "server::access", ?method, %peer, size = size; "{size} bytes sent");
```

With `tracing`, it prints this line:

```text
 INFO server::access: 42 bytes sent method=Get peer=127.0.0.1 size=42
```

- **The target** is a string literal behind `target:`. Without it, the target is the path of the
  module.
- **The fields** end with a `;`, which a call without fields leaves out. Each key can stand once in
  a call.
- **The message** is written as for `format!`, with a string literal first.

A field has one of these forms:

| Form | What is recorded |
| --- | --- |
| `key = value` | The value with its type, as [`LogValue`](./log_value.md) gives it |
| `key = %value` | The `Display` text of the value |
| `key = ?value` | The `Debug` text of the value |
| `%key`, `?key` | The same two, for a variable named `key` |

A value is only borrowed, so `name = self.name` leaves the field in its place. Numbers, `bool`, and
strings can be recorded with their type. Other types need `%` or `?`, or [an impl of
`LogValue`](./log_value.md).

The fields and the message are evaluated only when the [filter](./can_filter_log.md) wants the line.
In the next function, `count_connections` does not run while debug lines are off:

```rust
#[cgp_fn]
#[handle_log]
pub fn report(&self) {
    log_debug!(connections = count_connections(); "report");
}
```

An `.await` or a `?` inside a field works as it does in the rest of the function.

### Errors as fields

An error can be recorded as text, or as an error with its sources. The second form needs a cast:

```rust
#[cgp_fn]
#[handle_log]
pub fn report_failure(&self, error: io::Error) {
    log_warn!(error = &error as &(dyn Error + 'static); "cannot read the file");
    log_warn!(%error; "cannot read the file");
}
```

### A level chosen at runtime

`log_any_level!` takes a value of the type [`AnyLogLevel`](./log_levels.md) in front of the fields:

```rust
#[cgp_fn]
#[handle_log]
pub fn log_status(&self, status: u16) {
    let level = if status >= 500 { AnyLogLevel::Error } else { AnyLogLevel::Info };

    log_any_level!(level, status = status; "request done");
}
```

The wiring sees these calls as a level of their own. It cannot drop only the `Info` lines among
them. The library behind the logger can, as `tracing` does through its subscriber.

### Functions without a receiver

In a function with a receiver, the logger gets the context, through
[`CanLogWithContext`](./can_log_with_context.md). A function without one logs through
[`CanLog`](./can_log.md), and its lines have no [fields of the context](./has_common_log_fields.md):

```rust
#[cgp_fn]
#[handle_log]
pub fn log_start(version: &str) {
    log_info!(version = version; "starting");
}
```

The receiver can have the same forms as for
[`#[handle_error]`](../error-handling/handle_error.md#functions-without-a-receiver). A call under
`Pin<&mut Self>` or `&Arc<Self>` fails with a missing `Borrow` bound. Move the call into a function
with `&self` there.

### Providers and modules

On a `#[cgp_impl]` block, the attribute covers every method. On a `#[cgp_module]`, it covers every
function of the module:

```rust
#[cgp_impl(new NotifyByLog)]
#[handle_log]
impl Notifier {
    fn notify(&self, recipient: &str) {
        log_info!("notified {recipient}");
    }
}

#[cgp_module]
#[handle_log]
pub mod lifecycle {
    pub fn start(&self) {
        log_info!("started");
    }

    pub fn stop(&self) {
        log_info!("stopped");
    }
}
```

Calls inside a closure, an `async` block, or a macro such as `vec![a, b]` work as well. A nested
`fn` or `impl` is left as it is, because it has its own `self`.

A `#[cfg]` on a call removes the call and leaves its bounds. The context still needs a filter and a
logger for that level. To leave out a level, wire its filter to [`IgnoreLog`](./ignore_log.md).

## Expansion

Take this function:

```rust
#[cgp_fn]
#[handle_log]
pub fn serve(&self, #[implicit] name: &str, port: u16) {
    log_info!(target: "server", port = port, %name; "listening on {port}");
}
```

The macro collects two bounds for each level, and writes the call as a check of the filter with a
call of the logger inside. The paths are shortened here:

```rust
pub trait Serve {
    fn serve(&self, port: u16);
}

impl<__Context__> Serve for __Context__
where
    Self: CanFilterLog<LevelInfo>
        + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
    Self: HasField<Symbol!("name"), Value: AsRef<str>>,
{
    fn serve(&self, port: u16) {
        let name: &str = AsRef::as_ref(self.get_field(PhantomData::<Symbol!("name")>));
        {
            static __CGP_LOG_SITE: LogSite =
                LogSite::new("server", module_path!(), file!(), line!());
            const __CGP_LOG_KEYS: &[&str; 2] = &["port", "name"];

            if <Self as CanFilterLog<LevelInfo>>::log_enabled(
                &LevelInfo,
                &__CGP_LOG_SITE,
                __CGP_LOG_KEYS,
            ) {
                let __cgp_log_value_0 = &(port);
                let __cgp_log_value_1 = &(name);

                <Self as CanLogWithContext<LevelInfo, LogEvent<'_>>>::log_with_context(
                    Borrow::<Self>::borrow(&self),
                    LevelInfo,
                    LogEvent {
                        site: &__CGP_LOG_SITE,
                        message: format_args!("listening on {port}"),
                        fields: LogFields::new(
                            __CGP_LOG_KEYS,
                            &[
                                __cgp_log_value_0 as &dyn LogValue,
                                &LogDisplay(__cgp_log_value_1) as &dyn LogValue,
                            ],
                        ),
                    },
                );
            }
        };
    }
}
```

The trait `Serve` does not show that the function logs, because the bounds are on the impl. Without
a receiver, `CanLog` and `log` take the place of the two longer names, and the context argument is
gone. For `log_any_level!`, the level type is `AnyLogLevel`.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html), the arguments
of the macros are as follows. `log_trace!` to `log_error!` take `LogArgs`, and `log_any_level!`
takes `LogAnyLevelArgs`:

```text
LogArgs -> LogTarget? LogFields? LogMessage
LogAnyLevelArgs -> LogTarget? Expression `,` LogFields? LogMessage
LogTarget -> `target` `:` STRING_LITERAL `,`
LogFields -> LogField ( `,` LogField )* `,`? `;`
LogField -> IDENTIFIER `=` LogSigil? Expression | LogSigil IDENTIFIER
LogSigil -> `%` | `?`
LogMessage -> STRING_LITERAL ( `,` Expression )* `,`?
```

## Errors

**A field of a type that is no `LogValue`.** `log_warn!(error = error; "..")` with an `io::Error`
fails with `E0277`. [`cargo cgp check`](/docs/tooling/cargo-cgp/check) names the field and its type:

```text
error[E0277]: [CGP-E083] the log field `error` has the type `std::io::Error`, which is not a `LogValue`
```

Record the text, as `%error`, or cast [the error](#errors-as-fields).

**A `String` or a `Box` as the value.** These are values only with the feature `alloc` of `cgp`. The
crate `cgp-log-tracing` turns it on. Without that crate, turn it on yourself.

**A use of `self` that the context also needs.** The fields are evaluated first, and the context is
borrowed before the message. A field that moves `self` fails with `E0382`. A message argument that
borrows `self` mutably fails with `E0502`. Put such a value into a field or into a `let` in front of
the call.

**A call passed to your own macro.** This is an open bug. A `macro_rules!` macro that writes a
function and takes its body as an `$body:expr` fails with
``E0424: cannot find value `self` in this scope`` when the body logs. Let your macro write the call
itself, and pass it the values.

**Several mistakes at once.** A call that the attribute cannot read, such as
`log_info!(port; "listening")`, stops it before it looks at the calls of `#[handle_error]` in the
same function. Correct the log calls first, since the other errors appear after that.

Source:
[`handle_log/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/attributes/handle_log)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
