---
title: 'LogValue — the value of a log field'
description: 'The CGP trait for the values of log fields: the types that have it, an impl for your own type, optional values, and how a logger reads one.'
sidebar_label: 'LogValue'
sidebar_position: 11
slug: /reference/traits/log_value
---

# `LogValue`

`LogValue` is the trait of the values that a [log](./index.md) field can have. In [Context-Generic
Programming (CGP)](/docs/), a number reaches the logger as a number through it, and an error as an
error.

Implement it for a type of your own to use the type as `key = value`:

```rust
use core::fmt;

use cgp::core::log::{LogPrimitive, LogValue};
use cgp::prelude::*;

pub struct RequestId(pub u64);

impl fmt::Display for RequestId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "req-{}", self.0)
    }
}

impl LogValue for RequestId {
    fn log_value(&self) -> LogPrimitive<'_> {
        LogPrimitive::Any(self)
    }
}

#[cgp_fn]
#[handle_log]
pub fn accept(&self, id: RequestId) {
    log_info!(id = id; "accepted");
}
```

With `tracing`, the line ends in `accepted id=req-3`. Without the impl, `%id` records the same text.

## Forms

```rust
pub trait LogValue: Display {
    fn log_value(&self) -> LogPrimitive<'_>;
}
```

Import the trait and the types below from `cgp::core::log`. These types have an impl, and each gives
the variant of `LogPrimitive` beside it:

| Type | Variant |
| --- | --- |
| `str`, and `String` with the feature `alloc` of `cgp` | `Str` |
| `u8` to `u64`, `usize`, and their `NonZero` types | `U64` |
| `i8` to `i64`, `isize`, and their `NonZero` types | `I64` |
| `u128` and `i128`, and their `NonZero` types | `U128`, `I128` |
| `f32`, `f64` | `F64` |
| `bool` | `Bool` |
| `dyn Error + 'static`, also with `Send` and `Sync` | `Error` |
| `fmt::Arguments` | `Display` |
| `&T`, `&mut T`, `Wrapping<T>`, and `Box<T>` with the feature `alloc` | The variant of the value inside |

Other common types have none, such as `char`, `Cow<str>`, `Arc<str>`, `[u8]`, and a concrete error
type. Record them with `%` or `?`, or [cast the error](./handle_log.md#errors-as-fields).

Three wrappers turn a value into a `LogValue`:

- **`LogDisplay(value)`** and **`LogDebug(value)`** give its text. The forms `%value` and `?value`
  of the macros write them.
- **`LogOption(option)`** gives the value inside, and records nothing for `None`:

  ```rust
  #[cgp_fn]
  #[handle_log]
  pub fn finish(&self, size: Option<u64>) {
      log_info!(size = LogOption(size); "finished");
  }
  ```

### Reading a value

A logger calls `log_value()` and matches the variants that it knows. `LogPrimitive` can get more
variants in a later version, so the `match` needs a `_` arm. The `Display` of the value always works
there:

```rust
use cgp::core::log::{LogPrimitive, LogValue};

pub fn describe(value: &dyn LogValue) -> String {
    match value.log_value() {
        LogPrimitive::U64(number) => format!("number {number}"),
        LogPrimitive::Absent => "nothing".to_owned(),
        LogPrimitive::Any(any) => match any.as_any().downcast_ref::<RequestId>() {
            Some(id) => format!("request {}", id.0),
            None => format!("text {value}"),
        },
        _ => format!("text {value}"),
    }
}
```

`Any` is for the types that `cgp` does not know, such as `RequestId`. It holds a `dyn LogAny`, and
every `'static` type with `Display` implements this trait. A logger that knows the type gets it back
with `downcast_ref`.

Match `log_value()` itself, as here, or `*p` for a reference `p` to a `LogPrimitive`. A `match` on
`p` gives `any` one more reference, and `as_any` can then fail to compile with `E0521`, or find no
type.

Source:
[`value.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-log-extra/src/value.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
