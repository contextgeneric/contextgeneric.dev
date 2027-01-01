---
title: 'Build an application from small functions'
sidebar_label: 'Application builders'
sidebar_position: 4
slug: /concepts/application-builders
description: 'Why the constructor of a Rust application grows with every part, and how one function for each field replaces it while the compiler still finds a missing one.'
---

# Application builders

An application often has one function that sets up every part. It loads the configuration, opens the
database, and creates the cache:

```rust
pub struct App {
    pub config: Config,
    pub database: Database,
    pub cache: Cache,
}

impl App {
    pub fn new(name: &str, cache_size: &str) -> anyhow::Result<Self> {
        let config = Config {
            name: name.to_owned(),
            cache_size: cache_size.parse()?,
        };
        let database = Database {
            url: format!("db://{}", config.name),
        };
        let cache = Cache {
            capacity: config.cache_size,
        };

        Ok(Self {
            config,
            database,
            cache,
        })
    }
}
```

Each new part adds lines to `new`, and often a parameter. Everyone who adds a part edits the same
function. A second application with some of the same parts, such as a worker without a database, has
to copy the lines that it needs.

The function also has a strength. The last line compiles only when every field has a value. With
[Context-Generic Programming (CGP)](/docs/), the setup can be divided into independent functions
without losing this.

## One function for each field

The attribute [`#[builder]`](/docs/reference/attributes/builder) connects a function to one field.
It names the field, and a method that runs the function and sets the field:

```rust
use core::num::ParseIntError;

#[cgp_fn]
#[handle_error]
#[builder(config => init_config)]
pub fn parse_config(name: &str, cache_size: &str) -> Result<Config, Error> {
    let cache_size = cache_size
        .parse()
        .raise_and_wrap_error::<ParseIntError>("invalid cache size {cache_size:?}")?;

    Ok(Config {
        name: name.to_owned(),
        cache_size,
    })
}

#[cgp_fn]
#[handle_log]
#[builder(database => build_database)]
pub fn connect_database(&self, #[implicit] config: &Config) -> Database {
    let url = format!("db://{}", config.name);
    log_info!(%url; "connecting");

    Database { url }
}

#[cgp_fn]
#[builder(cache => build_cache)]
pub fn open_cache(&self, #[implicit] config: &Config) -> Cache {
    Cache {
        capacity: config.cache_size,
    }
}
```

No function names `App`, so each can be in the module or the crate that it belongs to.
`connect_database` says what it needs as an [implicit
argument](../core-ideas/implicit-arguments.md), here the `config` that another function has set.

The application derives [`CgpData`](/docs/reference/derives/derive_cgp_data), and a chain of the
methods builds it:

```rust
use cgp::core::field::traits::FinalizeBuild;

#[derive(CgpData)]
pub struct App {
    pub config: Config,
    pub database: Database,
    pub cache: Cache,
}

pub fn build_app(name: &str, cache_size: &str) -> anyhow::Result<App> {
    let app = App::init_config(name, cache_size)?
        .build_database()
        .build_cache()
        .finalize_build();

    Ok(app)
}
```

A worker with two of the fields uses two of the functions. Nothing is copied:

```rust
#[derive(CgpData)]
pub struct Worker {
    pub config: Config,
    pub cache: Cache,
}

pub fn build_worker() -> anyhow::Result<Worker> {
    Ok(Worker::init_config("jobs", "2")?.build_cache().finalize_build())
}
```

## The unfinished application

`init_config` has to return something before the database and the cache exist. It returns an
unfinished `App`, called a [partial record](/docs/reference/glossary#partial-record): a struct with
the same fields, whose type says which of them are set.

Each method exists only on a type that has the fields it reads. `build_database` needs `config`, so
it cannot be called before `init_config`. It returns a type with one more field set.
`finalize_build` exists only when all fields are set, and returns an ordinary `App`.

The compiler therefore still finds a missing field, and also a method in the wrong place.
[`cargo cgp check`](/docs/tooling/cargo-cgp/check) names the field:

| The chain | The error |
| --- | --- |
| Leaves out `build_cache()` | ``field `cache` of `App` is not set`` |
| Calls `build_database()` first, on `App::builder()` | ``field `config` of `App` is not set`` |
| Calls `build_cache()` twice | ``field `cache` of `App` is already set`` |

## Errors and logs before the application exists

`parse_config` raises an error, and `connect_database` logs. Both go through the
[wiring](/docs/reference/glossary#wiring) of a context, at a time when there is no finished `App`.
This works because an unfinished `App` uses the wiring of the finished one:

```rust
use cgp_error_anyhow::UseAnyhowError;
use cgp_log_tracing::LogToTracingComponents;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.core.log: LogToTracingComponents,
    }
}
```

`build_app("main", "four")` fails with an `anyhow` error, which `{:#}` prints like this:

```text
invalid cache size "four": invalid digit found in string
```

`Worker` has a table of its own, and can send its errors to another library.

## One call for the whole setup

The chain in `build_app` belongs to `App`. With
[`#[cgp_builder]`](/docs/reference/macros/cgp_builder), a chain becomes a function for every
application with the same fields:

```rust
#[cgp_builder]
#[finalize]
#[use_type(HasErrorType.Error)]
#[use_builder(InitConfig, BuildDatabase, BuildCache)]
pub fn load_app(name: &str, cache_size: &str) -> Result<Self, Error> {
    Ok(Self::init_config(name, cache_size)?.build_database().build_cache())
}
```

`App::load_app("main", "4")?` returns the finished application. Without `#[finalize]`, the function
is one more step that a longer chain can use.

## Parts that the wiring chooses

In the chains above, the code names each step. An application can also choose its parts in a table,
when the parts do not read each other. Each part is then a provider that returns a small struct, and
[`BuildAndMergeOutputs`](/docs/reference/providers/dispatch/build_and_merge_outputs) joins them:

```rust
use cgp::extra::dispatch::BuildAndMergeOutputs;
use cgp::extra::handler::{CanCompute, ComputerComponent};

#[derive(CgpData)]
pub struct ConfigPart {
    pub config: Config,
}

#[derive(CgpData)]
pub struct StoragePart {
    pub database: Database,
    pub cache: Cache,
}

#[cgp_producer]
pub fn demo_config() -> ConfigPart {
    ConfigPart {
        config: Config {
            name: "demo".to_owned(),
            cache_size: 1,
        },
    }
}

#[cgp_producer]
pub fn local_storage() -> StoragePart {
    StoragePart {
        database: Database {
            url: "db://localhost".to_owned(),
        },
        cache: Cache { capacity: 1 },
    }
}

pub struct DemoBuilder;

delegate_components! {
    DemoBuilder {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent:
            BuildAndMergeOutputs<App, Product![DemoConfig, LocalStorage]>,
    }
}

pub fn demo_app() -> App {
    DemoBuilder.compute(PhantomData::<()>, ())
}
```

`DemoBuilder` is a context that exists only to build the `App`. Another builder lists other parts.
The two forms differ in these points:

| | Builder functions | `BuildAndMergeOutputs` |
| --- | --- | --- |
| A part can read | The fields set before it, and its arguments | The fields of the builder |
| Errors and logs go through | The wiring of the application | The wiring of the builder |
| Another part means | Another method in the chain | Another entry in the list |

Use builder functions when one part needs the result of another, as the database needs the
configuration. They also read like ordinary code, so start with them.

## The limits of a builder

- **A function sees only what is set before it.** This includes the code behind the wiring. If the
  provider for errors reads a field of `App`, that field has to be set before the first function
  that can fail.
- **Code for the finished `App` alone does not reach the functions.** Examples are a component that
  `App` implements directly, and a field whose type names `App`, such as the notifier of a [runtime
  choice](../choosing-implementations/runtime-choice.md).
- **Each field is set once.** No function can change a field that another has set.
- **The builder does not manage the parts afterwards.** It has no scopes and creates nothing on
  demand, as a dependency-injection container can. The result is a plain struct.

## Where to go next

- [Builder functions](/docs/reference/extensible-data/builder-functions) in the reference says when
  to use each construct, and has a page for each of them.
- [Extensible records](../generic-data/extensible-records.md) explains the partial record, and other
  code that works on the fields of any struct.
- [Modular error handling](./modular-error-handling.md) and [Modular logging](./modular-logging.md)
  explain the two entries in the table of `App`.
- *Comparison:* [Dependency injection](/docs/comparisons/dependency-injection) sets CGP beside the
  containers of other languages.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
