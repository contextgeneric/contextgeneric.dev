---
title: 'HasErrorType — the error type of a context'
description: 'The CGP component that gives a context its one abstract error type, with the ways to bind it, its path, ErrorOf, and ErrorOnly.'
sidebar_label: 'HasErrorType'
sidebar_position: 2
slug: /reference/components/has_error_type
---

# `HasErrorType`

`HasErrorType` gives a context of [Context-Generic Programming (CGP)](/docs/) its one error type,
which [every function that fails](./index.md) on that context returns.

```rust
use cgp::core::error::error_type_provider;
use cgp::prelude::*;

#[cgp_component(Validator)]
#[use_type(HasErrorType.Error)]
pub trait CanValidate {
    fn validate(&self) -> Result<(), Error>;
}

pub struct App;

delegate_components! {
    App {
        type error_type_provider::Error = anyhow::Error;
    }
}
```

On `App`, `validate` returns a `Result<(), anyhow::Error>`. Another context can bind another type,
without a change to the trait.

## Forms

```rust
#[cgp_type]
#[prefix(@cgp.core.error in DefaultNamespace)]
pub trait HasErrorType {
    type Error: Debug;
}

pub type ErrorOf<Context> = <Context as HasErrorType>::Error;
```

The trait is in the prelude. Every error type has to implement `Debug`, so that generic code can
call `.unwrap()`. The trait has no methods. [`CanRaiseError`](./can_raise_error.md) and
[`CanWrapError`](./can_wrap_error.md) create and extend the errors.

### Binding the type

An application that uses [`UseAnyhowError`](./index.md#example) has its error type already. The
other ways are these:

- **A `type` statement,** as above. The key `Error` is imported through its module,
  `error_type_provider`, because a plain `Error` already means the abstract type in most modules.
- **A `type` statement with a path,** in a context that joins `DefaultNamespace`:

  ```rust
  delegate_components! {
      App {
          namespace DefaultNamespace;
          type @cgp.core.error.error_type_provider::Error = AppError;
      }
  }
  ```

- **A provider of a library crate,** under the key `ErrorTypeProviderComponent` from
  `cgp::core::error`. `UseAnyhowErrorType` binds `anyhow::Error`, and leaves the raising and
  wrapping to other entries.
- **A direct implementation,** since the trait is an ordinary one:

  ```rust
  impl HasErrorType for App {
      type Error = anyhow::Error;
  }
  ```

The attribute [`#[cgp_type]`](../abstract-types/cgp_type.md) generates the provider trait
`ErrorTypeProvider` and the key, as for any abstract type.

### Naming the type

- **`#[use_type(HasErrorType.Error)]`** imports the name `Error` into a trait, a function, or a
  provider. [`#[handle_error]`](./handle_error.md) includes this import.
- **`#[use_type(HasErrorType.{Error = AppError})]`** also fixes the type, for a provider that works
  only with `AppError`.
- **`ErrorOf<Context>`,** from `cgp::core::error`, names it in plain generic code.

### `ErrorOnly`

`ErrorOnly<E>`, also from `cgp::core::error`, is a context with the error type `E` and nothing else.
It serves a test of a function that needs only an error type:

```rust
use core::num::ParseIntError;

use cgp::core::error::{ErrorOf, ErrorOnly};
use cgp::prelude::*;

pub fn parse_port<Context>(raw: &str) -> Result<u16, ErrorOf<Context>>
where
    Context: HasErrorType<Error: From<ParseIntError>>,
{
    Ok(raw.parse::<u16>()?)
}

#[test]
fn test_parse_port() {
    assert_eq!(parse_port::<ErrorOnly<ParseIntError>>("80"), Ok(80));
}
```

`ErrorOnly::<E>::default()` gives a value of it, for a method with `&self`.

Source:
[`has_error_type.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-error/src/traits/has_error_type.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
