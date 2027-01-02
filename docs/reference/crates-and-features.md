---
title: 'Crates, features, and imports'
description: 'Which crates a Rust program with CGP depends on, what the alloc feature adds, and where to import the names that are not in the prelude.'
sidebar_label: 'Crates, features, and imports'
sidebar_position: 89
---

# Crates, features, and imports

A program with [Context-Generic Programming (CGP)](/docs/) depends on the crate `cgp`, and imports
most names from its prelude. This page lists the other names with their modules, and says when a
program needs a feature or a further crate.

## Example

`greet` needs only the prelude. `name_length` has a bound on the trait `HasField`, which comes from
another module:

```rust
use cgp::core::field::traits::HasField;
use cgp::prelude::*;

#[derive(HasField)]
pub struct Person {
    pub name: String,
}

#[cgp_fn]
pub fn greet(&self, #[implicit] name: &str) -> String {
    format!("Hello, {name}!")
}

pub fn name_length<T>(value: &T) -> usize
where
    T: HasField<Symbol!("name"), Value = String>,
{
    value.get_field(PhantomData).len()
}
```

## Crates

The crate `cgp` has every construct of this reference:

```bash
cargo add cgp
```

It needs Rust 1.89 or later on the stable toolchain. Your own crate can use the edition 2018, 2021,
or 2024.

Errors and logs go to a library through a crate of its own:

| You want | Add |
| --- | --- |
| Errors of the type `anyhow::Error` | [`cgp-error-anyhow`](/docs/projects/cgp-crates/error-backends/cgp-error-anyhow) |
| Logs in `tracing` | [`cgp-log-tracing`](/docs/projects/cgp-crates/logging-backends/cgp-log-tracing) |

The project [cgp-crates](/docs/projects/cgp-crates) has such crates for other libraries too. The
pages on [error handling](./error-handling/index.md) and [logging](./logging/index.md) show the
entry that an application adds to its wiring.

An error of rustc can name crates that you did not add, as in `cgp_core::cgp_field::traits`. These
crates are the parts of `cgp`, so import the name from `cgp`, as the table below gives it.

### The name of the dependency

The dependency has to be called `cgp`, because the code that the macros write names it so. With
`my_cgp = { package = "cgp", .. }` in `Cargo.toml`, the macros fail with `E0433`, and the message
says that `cgp` is not in the list of imported crates. To fix this, add one line to the root of your
crate:

```rust
extern crate my_cgp as cgp;
```

It has to stand in `lib.rs` or `main.rs`, outside every module. A `use my_cgp as cgp;` does not
work.

## The prelude

`use cgp::prelude::*;` imports every macro, attribute, and derive, apart from `#[blanket_trait]`.
Attributes such as `#[uses]`, which another macro reads, need no import at all. The prelude also has
these names:

| For | Names |
| --- | --- |
| Errors | `HasErrorType`, `CanRaiseError`, `CanRaiseErrorWithContext`, `CanWrapError`, `CanWrapErrorWithContext`, `FormattedArguments` |
| Logs | `CanLog`, `CanLogWithContext`, `CanFilterLog`, `HasCommonLogFields`, `LogEvent`, `AnyLogLevel` |
| Wiring | `UseType`, `DefaultNamespace`, `UseDelegate` |
| Tags and codes | `PhantomData`, from the standard library |

## Names outside the prelude

Import any other name from its module. The page of a construct gives the module as well:

| Module | Names |
| --- | --- |
| `cgp::core::component` | Providers for any component, such as `UseContext`, `UseDyn`, `AsDyn`, and `UseDispatch`; the traits behind the wiring, such as `DelegateComponent` and `IsProviderFor`; `DefaultImpls1` and `DefaultImpls2` |
| `cgp::core::types` | `HasType`, `TypeProvider`, `UseDelegatedType` |
| `cgp::core::error` | The keys and provider traits for errors, such as `ErrorRaiserComponent`; `RaiseErrorWithoutContext` and `WrapErrorWithoutContext` |
| `cgp::extra::error` | The other providers for errors, such as `RaiseFrom` and `DebugError` |
| `cgp::core::log` | The keys, provider traits, levels, and providers for logs |
| `cgp::core::field::traits` | The traits on fields, shapes, builders, and extractors, such as `HasField`, `HasFields`, and `BuildField` |
| `cgp::core::field::impls` | The getters, such as `UseField` and `CloneField`; the casts, such as `CanUpcast`; the markers, such as `IsPresent` |
| `cgp::core::field::functions` | `copy_value`, which you meet in the expansion of a getter |
| `cgp::core::field::types` | `Cons`, `Nil`, `Either`, `Void`, `Field`, `Index`, `Symbol`, `Chars`, `Life`, `MRef` |
| `cgp::core::base::traits` | `StaticFormat`, `ConcatPath`, `ErrorImplKind`, `DisplayImplKind` |
| `cgp::core::base::types` | `PathCons`, `IsImplemented`, `IsUnimplemented` |
| `cgp::core::macros` | `#[blanket_trait]` |
| `cgp::extra::handler` | The traits, keys, promotions, and combinators of the handlers |
| `cgp::extra::dispatch` | The dispatch combinators |
| `cgp::extra::monad` | The monads, in the modules `monadic`, `providers`, and `traits` |
| `cgp::extra::run`, `cgp::extra::runtime` | The runners, and the traits on a runtime |
| `cgp::extra::field::impls` | The optional fields of a builder |

### A derive without its trait

`#[derive(HasField)]` is in the prelude, and the trait `HasField` is not. Without the first line of
the example above, the bound fails:

```text
error[E0404]: cannot find trait `HasField` in this scope
```

The compiler then proposes `use cgp::macro_prelude::HasField;`. That module is meant for the code
that the macros write, so import the trait from the module in the table instead. The same holds for
the traits of the other derives, such as `HasFields` and `ExtractField`.

## The `alloc` feature

`cgp` has one feature, and it is off by default:

```bash
cargo add cgp --features alloc
```

It adds the parts that allocate memory:

- **[`DebugError`](./error-handling/debug_error.md) and
  [`DisplayError`](./error-handling/display_error.md),** which turn an error into text.
- **[`LogValue`](./logging/log_value.md) for `String` and `Box`,** for a log field of such a type.

Without the feature, an import of `DebugError` fails with `E0432`, and the message names the
feature.

`cgp` needs neither `std` nor `alloc` itself, so a `no_std` program can use it, also without an
allocator. `cgp-error-anyhow` needs an allocator.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
