---
title: 'WrapErrorWithoutContext — the plain wrapper'
description: 'The CGP provider that passes a wrap made in a method with &self on to the context''s plain CanWrapError, for wrappers that do not read the context.'
sidebar_label: 'WrapErrorWithoutContext'
sidebar_position: 15
slug: /reference/providers/error/wrap_error_without_context
---

# `WrapErrorWithoutContext`

`WrapErrorWithoutContext` is a provider of [Context-Generic Programming (CGP)](/docs/) for
[`CanWrapErrorWithContext`](./can_wrap_error_with_context.md). It drops the context and calls
[`CanWrapError`](./can_wrap_error.md), so that one provider serves [both kinds of
call](./index.md#rules-for-the-group).

Wire it beside a wrapper of your own that does not read the context:

```rust
use std::path::PathBuf;

use cgp::core::error::{
    ErrorTypeProviderComponent, ErrorWrapper, ErrorWrapperComponent,
    ErrorWrapperWithContextComponent, WrapErrorWithoutContext,
};
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowErrorType;

#[cgp_impl(new WrapPath)]
#[use_type(HasErrorType.{Error = anyhow::Error})]
impl ErrorWrapper<PathBuf> {
    fn wrap_error(error: Error, path: PathBuf) -> Error {
        error.context(format!("in {}", path.display()))
    }
}

pub struct App;

delegate_components! {
    App {
        ErrorTypeProviderComponent: UseAnyhowErrorType,
        ErrorWrapperComponent: WrapPath,
        ErrorWrapperWithContextComponent: WrapErrorWithoutContext,
    }
}
```

## Forms

The provider accepts every detail that the context wraps through `CanWrapError`. Import it from
`cgp::core::error`.

The ready-made wrappers, such as [`DiscardDetail`](./discard_detail.md) and those of
`cgp-error-anyhow`, already do the same under the key `ErrorWrapperWithContextComponent`.
[`RaiseErrorWithoutContext`](./raise_error_without_context.md) is the same provider for raising.

Source:
[`providers.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-error/src/providers.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
