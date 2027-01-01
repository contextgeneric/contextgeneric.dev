---
title: 'Build an application from functions'
description: 'Build a Rust struct with one function for each field, checked by the compiler: the CGP attributes #[builder], #[cgp_builder], and #[finalize].'
sidebar_label: 'Overview'
sidebar_position: 0
---

# Builder functions

A constructor that sets up a whole application grows with every new part. With the
constructs on this page, [Context-Generic Programming (CGP)](/docs/) builds the application from one
function for each field, and the compiler still checks that no field is missing.

## Example

Each function returns the value of one field. `#[builder]` names the field, and the method that
fills it:

```rust
use std::num::ParseIntError;

use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
#[builder(config => init_config)]
pub fn parse_config(name: &str, cache_size: &str) -> Result<Config, Error> {
    let cache_size = cache_size
        .parse()
        .raise_and_wrap_error::<ParseIntError>("invalid cache size {cache_size:?}")?;

    Ok(Config { name: name.to_owned(), cache_size })
}

#[cgp_fn]
#[builder(database => build_database)]
pub fn connect_database(&self, #[implicit] config: &Config) -> Database {
    Database { url: format!("db://{}", config.name) }
}

#[cgp_fn]
#[builder(cache => build_cache)]
pub fn open_cache(&self, #[implicit] config: &Config) -> Cache {
    Cache { capacity: config.cache_size }
}
```

The functions do not name the application, and can stand in different modules. The application
derives `CgpData`, and a chain of the methods builds it:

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

## An application that is not finished

`init_config` returns an `App` whose `config` is set and whose other fields are still missing. This
is a [partial record](/docs/reference/glossary#partial-record), a struct whose type says which
fields it has. Each method after it is a [builder step](/docs/reference/glossary#builder-step). It
runs its function on the unfinished application, puts the result into the field, and returns an
application with one field more.

The types put the steps in order. `connect_database` reads `config`, so `build_database` exists only
once `config` is set. `finalize_build` exists only when every field is set, and returns the `App`.
[Application builders](/docs/concepts/application-builders) compares this with a plain constructor.

## Errors and logs of a step

`parse_config` raises an error before any `App` exists. This works because the unfinished
application uses the wiring of the finished one:

```rust
use cgp_error_anyhow::UseAnyhowError;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
    }
}
```

`build_app("main", "four")` fails with this `anyhow` error, printed with `{:#}`:

```text
invalid cache size "four": invalid digit found in string
```

The setup is that of [error handling](../../error-handling/index.md), and a step can log in the same
way.

## One call for the whole build

[`#[cgp_builder]`](./cgp_builder.md) gives a chain of steps a name. With
[`#[finalize]`](./finalize.md), it also finishes the build:

```rust
#[cgp_builder]
#[finalize]
#[use_type(HasErrorType.Error)]
#[use_builder(InitConfig, BuildDatabase, BuildCache)]
pub fn load_app(name: &str, cache_size: &str) -> Result<Self, Error> {
    Ok(Self::init_config(name, cache_size)?.build_database().build_cache())
}
```

`App::load_app("main", "4")?` now returns an `App`. Another application with these three fields can
call it too.

## When to use it

A plain constructor already refuses a missing field. Move to builder functions when its parts should
be apart: the setup of a database belongs to its own module, or several applications share it.

| You need | Use |
| --- | --- |
| A struct with a few fields that one function fills | A struct literal |
| A function that fills one field, or several | [`#[builder]`](./builder.md) |
| A name for several steps, or a build in one call | [`#[cgp_builder]`](./cgp_builder.md) |
| Independent parts, which each application names in its wiring | [`BuildAndMergeOutputs`](../../handlers/dispatch/build_and_merge_outputs.md) |
| A field set by hand, or from a default | The [builder traits](../builder-traits/index.md) |

An application takes the steps that it has fields for. A `Worker` without a database leaves that
step out:

```rust
Ok(Worker::init_config("jobs", "2")?.build_cache().finalize_build())
```

## Rules for the group

- **Imports:** the attributes are in the prelude. `App::builder()` and `.finalize_build()` need
  `HasBuilder` and `FinalizeBuild` from `cgp::core::field::traits`. To call a step from another
  module, import its trait, such as `BuildCache`.
- **Each field is set once.** A step cannot change a field that is already there.
- **A step sees only the wiring and the fields that are set.** A trait that `App` implements
  directly, a provider written for `App` alone, and a [runtime
  choice](../../runtime-choice/index.md) are not available before `finalize_build`.
- **The type derives [`CgpData`](../shapes/derive_cgp_data.md)** or `CgpRecord`. With
  `#[derive(BuildField)]` alone, the unfinished type has [no
  wiring](../shapes/derive_cgp_data.md#wiring-of-an-unfinished-struct).
- **`cargo cgp check` names the field** when a chain is wrong:

  | The chain | The error |
  | --- | --- |
  | `App::builder().build_database()` | ``field `config` of `App` is not set`` |
  | `App::init_config(..)?.build_database().finalize_build()` | ``field `cache` of `App` is not set`` |
  | `App::init_config(..)?.build_cache().build_cache()` | ``field `cache` of `App` is already set`` |

## The constructs

| Construct | What it does |
| --- | --- |
| [`#[builder]`](./builder.md) | Makes a function fill a field of an application under construction |
| [`#[cgp_builder]`](./cgp_builder.md) | Joins several steps into one with a name of its own |
| [`#[use_builder]`](./use_builder.md) | Lists the steps that such a function calls |
| [`#[finalize]`](./finalize.md) | Lets such a function return the finished application |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
