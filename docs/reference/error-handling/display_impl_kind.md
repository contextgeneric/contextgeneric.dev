---
title: 'DisplayImplKind — does a type have Display?'
description: 'The CGP trait that says whether a type implements Display, so that one provider can wrap errors with text and with messages.'
sidebar_label: 'DisplayImplKind'
sidebar_position: 18
slug: /reference/traits/display_impl_kind
---

# `DisplayImplKind`

`DisplayImplKind` says for a type whether it implements `Display`. With it, one [error
provider](./index.md) of [Context-Generic Programming (CGP)](/docs/) can wrap an error with any
text, and with a [`FormattedArguments`](./formatted_arguments.md), which has no `Display`.

```rust
use core::fmt::Display;

use cgp::core::base::traits::DisplayImplKind;
use cgp::core::base::types::{IsImplemented, IsUnimplemented};
use cgp::core::error::{ErrorWrapper, ErrorWrapperComponent};
use cgp::prelude::*;

pub trait IntoDetail<Kind> {
    fn into_detail(self) -> String;
}

impl<Detail: Display> IntoDetail<IsImplemented> for Detail {
    fn into_detail(self) -> String {
        self.to_string()
    }
}

impl IntoDetail<IsUnimplemented> for FormattedArguments<'_> {
    fn into_detail(self) -> String {
        self.arguments.to_string()
    }
}

#[cgp_impl(new WrapInBrackets)]
#[use_type(HasErrorType.{Error = anyhow::Error})]
impl<Detail> ErrorWrapper<Detail>
where
    Detail: DisplayImplKind + IntoDetail<Detail::Kind>,
{
    fn wrap_error(error: Error, detail: Detail) -> Error {
        error.context(format!("[{}]", detail.into_detail()))
    }
}
```

## Forms

```rust
pub trait DisplayImplKind {
    type Kind;
}
```

Import the trait from `cgp::core::base::traits`. Its kinds are those of
[`ErrorImplKind`](./error_impl_kind.md#forms), which also shows how to declare [a type of your
own](./error_impl_kind.md#a-type-of-your-own). Every type that implements `Display` has the kind
`IsImplemented`, so a `String` or a `&str` needs no declaration here.

Source:
[`impl_kind.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-base-types/src/traits/impl_kind.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
