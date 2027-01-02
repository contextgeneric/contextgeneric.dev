---
title: '#[cgp_builder] — several steps in one'
description: 'Give a chain of CGP builder steps a name, so that one call runs them all: receivers, branches, shared error types, and the checks.'
sidebar_label: '#[cgp_builder]'
sidebar_position: 2
slug: /reference/macros/cgp_builder
---

# `#[cgp_builder]`

`#[cgp_builder]` turns a function that calls [builder steps](./index.md) into a step itself. In
[Context-Generic Programming (CGP)](/docs/), one function can thus set several fields of any
application that has them.

```rust
use cgp::core::field::traits::FinalizeBuild;
use cgp::prelude::*;

#[cgp_builder]
#[use_builder(BuildDatabase, BuildCache => Built)]
pub fn build_storage(self) -> Built {
    self.build_database().build_cache()
}

pub fn build_app() -> anyhow::Result<App> {
    Ok(App::init_config("main", "4")?.build_storage().finalize_build())
}
```

[`#[use_builder]`](./use_builder.md) lists the traits of the steps in the order of the calls.
`Built` is the name that it gives to the application after the last step.

## Forms

The attribute stands on a free function. The trait gets the function's name in PascalCase, here
`BuildStorage`. Name it yourself with an argument, as `#[cgp_builder(BuildEverything)]`.

The body calls the methods of the steps, such as `build_database`, and not the functions behind
them. An `async fn` has [`#[async_trait]`](../../components/async_trait.md) below the attribute, and
awaits its async steps.

### The receiver

- **`self` or `mut self`** continues a build, as above.
- **No receiver** starts one. The first step is then one without a receiver as well, called on
  `Self`:

  ```rust
  #[cgp_builder]
  #[use_type(HasErrorType.Error)]
  #[use_builder(InitConfig, BuildStorage => Built)]
  pub fn init_app(name: &str, cache_size: &str) -> Result<Built, Error> {
      Ok(Self::init_config(name, cache_size)?.build_storage())
  }
  ```

  The second step here is the function from the start of this page.

`&self` and `&mut self` are refused, because each step takes the unfinished struct by value.

### The return type

Return the name of the last step's output, alone or in a `Result`. With
[`#[finalize]`](./finalize.md), return the finished struct. `Self::Output` fails with an `E0275`.

### Steps that can fail

`#[use_type(HasErrorType.Error)]` imports the error type of the application, and lets `?` pass on
the errors of the steps. A step with an error of its own needs a conversion:

```rust
use std::num::ParseIntError;

#[cgp_builder]
#[use_type(HasErrorType.Error)]
#[use_builder(InitConfig, BuildDatabase, BuildSizedCache => Built)]
pub fn init_with_cache(name: &str, size: &str) -> Result<Built, Error>
where
    Error: From<ParseIntError>,
{
    Ok(Self::init_config(name, "1")?.build_database().build_sized_cache(size)?)
}
```

### Several chains

A function can choose between chains at runtime. Each has a `#[use_builder]` of its own:

```rust
#[cgp_builder]
#[use_builder(BuildDatabase => WithDatabase, BuildCache => Built)]
#[use_builder(BuildDatabase => WithDatabase, BuildDefaultCache => Built)]
pub fn build_rest(self, configured: bool) -> Built {
    let with_database: WithDatabase = self.build_database();

    if configured {
        with_database.build_cache()
    } else {
        with_database.build_default_cache()
    }
}
```

All chains have to set the same fields, and the application needs what every chain needs. [The rules
for several chains](./use_builder.md#several-chains) have the details.

### Other attributes

The function can have generic parameters and a `where` clause, which can bound a named output, as
`where Built: CanRaiseError<String>`. It does not take the other attributes of `#[cgp_fn]`:

| Refused | Write |
| --- | --- |
| `#[uses]`, `#[extend]`, `#[extend_where]` | The bound in the `where` clause |
| `#[implicit]` arguments | The read in a step |
| `#[handle_error]`, `#[handle_log]` | The call in a step |
| `#[builder]` | Nothing, since the function is a step already |
| `#[use_provider]`, `#[impl_generics]` | Nothing, since a chain does not need them |

## Expansion

`build_storage` becomes a trait and an impl:

```rust
pub trait BuildStorage: IsCompositeBuilderStep {
    type Output;

    fn build_storage(self) -> Self::Output;
}

impl<__Context__, __Chain0Step0__, Built> BuildStorage for __Context__
where
    Self: BuildDatabase<Output = __Chain0Step0__>,
    __Chain0Step0__: BuildCache<Output = Built>,
{
    type Output = Built;

    fn build_storage(self) -> Self::Output {
        self.build_database().build_cache()
    }
}
```

Each step is a bound on the output of the one before it. `IsCompositeBuilderStep`, from
`cgp::core::field::traits`, marks the trait for tools and holds for every type.

An import of `#[use_type]` adds a bound for each output, as
`Built: HasErrorType<Error = <Self as HasErrorType>::Error>`. It tells the compiler that the
unfinished struct and the finished one have the same error type.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html), the argument
of the attribute is:

```text
CgpBuilderArgs -> IDENTIFIER?
```

## Errors

**Steps in another order than the list.** The body is checked against the list before any call. This
one lists `BuildConfig` first and calls `build_database` first:

```rust
#[cgp_builder]
#[use_builder(BuildConfig, BuildDatabase => Built)]
pub fn build_all(self, name: &str) -> Built {
    self.build_database().build_config(name)
}
```

```text
error[E0599]: no method named `build_database` found for type parameter `__Context__` in the current scope
```

Do not follow the help of Rust, which proposes a bound on `__Context__`. Put the calls and the list
into one order. [`cargo cgp check`](/docs/tooling/cargo-cgp/check) names the step that comes first.

**A listed step that the body never calls** is no error. This function compiles, and an application
still needs the fields and the wiring for the cache:

```rust
#[cgp_builder]
#[use_builder(BuildDatabase => WithDatabase, BuildCache => Built)]
pub fn build_half(self) -> WithDatabase {
    self.build_database()
}
```

List only the steps that the body calls, and return the name of the last one.

**A function that compiles and fails at every call** has [chains that do not fit
together](./use_builder.md#errors).

**Open bug:** `#[inline]` fails, and `#[must_use]` gives a warning, because the macro puts both on
the trait.

Source:
[`cgp_builder/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/cgp_builder)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
