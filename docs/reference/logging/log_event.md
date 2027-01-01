---
title: 'LogEvent — one log line on its way'
description: 'The type that carries the place, the message, and the fields of a CGP log line to the logger, with LogSite and LogFields.'
sidebar_label: 'LogEvent'
sidebar_position: 10
slug: /reference/types/log_event
---

# `LogEvent`

`LogEvent` holds one line of a [log](./index.md) on its way to the logger: its place in the source,
its message, and its fields. The macros of [`#[handle_log]`](./handle_log.md) in
[Context-Generic Programming (CGP)](/docs/) create one for each line.

You read it in a logger of your own. This one prints every part:

```rust
use core::fmt::Debug;

use cgp::core::log::{LoggerWithContext, LoggerWithContextComponent};
use cgp::prelude::*;

fn to_line<Level: Debug>(level: Level, event: &LogEvent<'_>) -> String {
    let mut line = format!("{level:?} {}: {}", event.site.target, event.message);

    for (key, value) in event.fields.keys().iter().zip(event.fields.values()) {
        line.push_str(&format!(" {key}={value}"));
    }

    line
}

#[cgp_impl(new PrintEvent)]
impl<'a, Level: Debug> LoggerWithContext<Level, LogEvent<'a>> {
    fn log_with_context(&self, level: Level, event: LogEvent<'a>) {
        println!("{}", to_line(level, &event));
    }
}
```

A line from the overview then reads `LevelInfo server: listening port=8080`.

## Forms

```rust
pub struct LogEvent<'a> {
    pub site: &'static LogSite,
    pub message: Arguments<'a>,
    pub fields: LogFields<'a>,
}

pub struct LogSite {
    pub target: &'static str,
    pub module_path: &'static str,
    pub file: &'static str,
    pub line: u32,
}
```

`LogEvent` is in the prelude. `LogSite` and `LogFields` are in `cgp::core::log`.

- **`site`** is the place of the call. It is a `static` with an address of its own, by which a
  logger can recognize the call again.
- **`message`** is not formatted yet. It becomes text when the logger prints it.
- **`fields`** has the names in `keys()` and the values in `values()`, which have the same length.
  Each value is a [`LogValue`](./log_value.md).

An event borrows all of this for the time of the call. A logger that passes lines to another thread
has to format or copy them first.

### An event by hand

Code without the macros creates an event itself, and asks the [filter](./can_filter_log.md) first:

```rust
use cgp::core::log::{LevelInfo, LogFields, LogSite};

pub fn log_listening<Context>(port: u16)
where
    Context: CanFilterLog<LevelInfo> + for<'a> CanLog<LevelInfo, LogEvent<'a>>,
{
    static SITE: LogSite = LogSite::new("server", module_path!(), file!(), line!());
    const KEYS: [&str; 1] = ["port"];

    if Context::log_enabled(&LevelInfo, &SITE, &KEYS) {
        Context::log(
            LevelInfo,
            LogEvent {
                site: &SITE,
                message: format_args!("listening"),
                fields: LogFields::new(&KEYS, &[&port]),
            },
        );
    }
}
```

`LogFields::new` takes two arrays of the same length. Two keys with one value fail to compile, with
`expected an array with a size of 2`.

Source:
[`event.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-log-extra/src/event.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
