---
title: 'RaiseErrorWithoutContext — the plain raiser'
description: 'The CGP provider that passes a raise made in a method with &self on to the context''s plain CanRaiseError, for raisers that do not read the context.'
sidebar_label: 'RaiseErrorWithoutContext'
sidebar_position: 14
slug: /reference/providers/error/raise_error_without_context
---

# `RaiseErrorWithoutContext`

`RaiseErrorWithoutContext` is a provider of [Context-Generic Programming (CGP)](/docs/) for
[`CanRaiseErrorWithContext`](./can_raise_error_with_context.md). It drops the context and calls
[`CanRaiseError`](./can_raise_error.md), so that one provider serves [both kinds of
call](./index.md#rules-for-the-group).

Wire it beside a raiser of your own that does not read the context:

```rust
use core::num::ParseIntError;

use anyhow::anyhow;
use cgp::core::error::{
    ErrorRaiser, ErrorRaiserComponent, ErrorRaiserWithContextComponent,
    ErrorTypeProviderComponent, RaiseErrorWithoutContext,
};
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowErrorType;

#[cgp_impl(new RaiseParseError)]
#[use_type(HasErrorType.{Error = anyhow::Error})]
impl ErrorRaiser<ParseIntError> {
    fn raise_error(error: ParseIntError) -> Error {
        anyhow!("not a number: {error}")
    }
}

pub struct App;

delegate_components! {
    App {
        ErrorTypeProviderComponent: UseAnyhowErrorType,
        ErrorRaiserComponent: RaiseParseError,
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
    }
}
```

## Forms

The provider accepts every source type that the context raises through `CanRaiseError`. Import it
from `cgp::core::error`.

The ready-made raisers, such as [`RaiseFrom`](./raise_from.md) and those of `cgp-error-anyhow`,
already do the same under the key `ErrorRaiserWithContextComponent`. A context that names one of
them under both keys does not need this entry. It saves repetition when [each source
type](./can_raise_error.md#one-provider-for-each-source-type) has a provider of its own.

An error library that records the line of a raise still records that of the original call.

Source:
[`providers.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-error/src/providers.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
