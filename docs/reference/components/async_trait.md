---
title: '#[async_trait] — async methods in traits'
description: 'Declare async fn methods in a CGP trait without the async_fn_in_trait warning. The attribute boxes no future and does not promise that it is Send.'
sidebar_label: '#[async_trait]'
sidebar_position: 4
slug: /reference/macros/async_trait
---

# `#[async_trait]`

`#[async_trait]` lets a trait have `async fn` methods without a warning. Put it on each
[component](./index.md) of [Context-Generic Programming (CGP)](/docs/) with such a method.

```rust
#[async_trait]
#[cgp_component(StorageObjectFetcher)]
#[use_type(HasErrorType.Error)]
pub trait CanFetchStorageObject {
    async fn fetch_storage_object(&self, object_id: &str) -> Result<Vec<u8>, Error>;
}
```

The provider writes an ordinary `async fn`, and needs no attribute for it:

```rust
use std::io;

#[cgp_impl(new FetchLocalObject)]
#[handle_error]
impl StorageObjectFetcher {
    async fn fetch_storage_object(
        &self,
        #[implicit] local_dir: &str,
        object_id: &str,
    ) -> Result<Vec<u8>, Error> {
        tokio::fs::read(format!("{local_dir}/{object_id}")).await.raise_error::<io::Error>()
    }
}
```

## Forms

The attribute has no arguments, and its place depends on the macro beside it:

| With | Place |
| --- | --- |
| [`#[cgp_component]`](./cgp_component.md) | Above or below it, on the trait |
| [`#[cgp_fn]`](../functions/cgp_fn.md) | Below it, on the `async fn` |
| [`#[cgp_module]`](../functions/cgp_module.md) | Below it, on the module, which then needs `use cgp::prelude::*;` |
| No other macro | On the trait |

A provider can also write such a method as a function that returns a future:

```rust
#[cgp_component(Counter)]
#[async_trait]
pub trait CanCount {
    async fn count(&self) -> u32;
}

#[cgp_impl(new CountOne)]
impl Counter {
    fn count(&self) -> impl Future<Output = u32> {
        async { 1 }
    }
}
```

**The trait does not promise that the future is `Send`.** An executor with several threads, such as
that of `tokio::spawn`, needs this promise. [Recovering `Send` bounds](/docs/concepts/send-bounds)
shows how an application adds it.

**The `async-trait` crate** has an attribute of the same name, which puts each future into a `Box`.
Use that one for a component whose provider is [chosen at
runtime](../runtime-choice/derive_dyn.md#async-methods), since a trait object cannot have an
`async fn`.

## Expansion

The macro adds one attribute to the trait, and changes nothing else:

```rust
#[allow(async_fn_in_trait)]
pub trait CanFetch {
    async fn fetch(&self, id: &str) -> Vec<u8>;
}
```

Rust gives the warning `async_fn_in_trait` because callers of a public trait may need to know more
about the future, such as that it is `Send`. CGP answers this need in the application, as above.

## Errors

**An option of the other crate.** `#[async_trait(?Send)]` compiles, and the option has no effect.

**A crate that forbids the lint.** `#![forbid(async_fn_in_trait)]` fails with `E0453` at each
`#[async_trait]`, because Rust lets nothing allow a forbidden lint. `#![deny(async_fn_in_trait)]`
works.

Source:
[`cgp-async-macro/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-async-macro/src)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
