---
title: 'Connect a method call to the provider it selects'
sidebar_label: 'Consumer and provider traits'
sidebar_position: 2
slug: /concepts/consumer-and-provider-traits
description: 'How CGP splits one trait into a consumer trait for callers and a provider trait for implementations, and how wiring connects a call to its provider.'
---

# Consumer and provider traits

An application fetches stored objects from Amazon S3, and its tests read them from a local folder.
In ordinary Rust, both types implement one trait:

```rust
pub trait CanFetchStorageObject {
    fn fetch_storage_object(&self, object_id: &str) -> anyhow::Result<Vec<u8>>;
}

pub struct App {
    pub storage_client: aws_sdk_s3::Client,
    pub bucket_id: String,
}

pub struct TestApp {
    pub local_dir: String,
}

impl CanFetchStorageObject for App {
    fn fetch_storage_object(&self, object_id: &str) -> anyhow::Result<Vec<u8>> {
        // fetch `object_id` from `self.bucket_id` through `self.storage_client`
    }
}

impl CanFetchStorageObject for TestApp {
    fn fetch_storage_object(&self, object_id: &str) -> anyhow::Result<Vec<u8>> {
        Ok(std::fs::read(format!("{}/{object_id}", self.local_dir))?)
    }
}
```

Code that fetches an object works with `App` and with `TestApp`. The S3 request is left out here.
The method is synchronous to keep the example short, while a real storage client is async, as the
tutorial [Swap a Storage Backend per Application](/docs/tutorials/storage-backend) shows.

The trouble starts when a second application wants to fetch from S3 too. Its implementation would be
a copy of the first. A [blanket implementation](/docs/reference/glossary#blanket-implementation) for
every type with an S3 client could be shared, and so could one for every type with a folder. But
Rust does not accept both:

```rust
impl<T: HasS3Client> CanFetchStorageObject for T { /* ... */ }
impl<T: HasLocalDir> CanFetchStorageObject for T { /* ... */ }   // error[E0119]
```

A type may have a client and a folder, and would then have two implementations of one trait.
[Bypassing coherence](./coherence.md) explains why Rust rules this out.

[Context-Generic Programming (CGP)](/docs/) extends Rust with pluggable trait implementations by
giving the two sides of a trait a trait each. Callers use one of them, and implementations target
the other.

## Splitting one trait in two

[`#[cgp_component]`](/docs/reference/macros/cgp_component) makes a component of the trait, and
[`#[cgp_impl]`](/docs/reference/macros/cgp_impl) writes an implementation that has a name:

```rust
use cgp::prelude::*;

#[cgp_component(StorageObjectFetcher)]
pub trait CanFetchStorageObject {
    fn fetch_storage_object(&self, object_id: &str) -> anyhow::Result<Vec<u8>>;
}

#[cgp_impl(new FetchS3Object)]
impl StorageObjectFetcher {
    fn fetch_storage_object(
        &self,
        #[implicit] storage_client: &aws_sdk_s3::Client,
        #[implicit] bucket_id: &str,
        object_id: &str,
    ) -> anyhow::Result<Vec<u8>> {
        // fetch `object_id` from `bucket_id` through `storage_client`
    }
}

#[cgp_impl(new FetchLocalObject)]
impl StorageObjectFetcher {
    fn fetch_storage_object(
        &self,
        #[implicit] local_dir: &str,
        object_id: &str,
    ) -> anyhow::Result<Vec<u8>> {
        Ok(std::fs::read(format!("{local_dir}/{object_id}"))?)
    }
}
```

`FetchS3Object` and `FetchLocalObject` are **providers**. Each says which fields it needs, as
[implicit arguments](./implicit-arguments.md), and neither names an application.

Behind this code are two traits. The **consumer trait** is the one that you wrote, and callers use
it. The macro adds the **provider trait**. In it, the type that the method runs on is no longer
`Self`. It is a parameter, `Context`, and the method gets the value as an ordinary argument:

```rust
// what callers use
pub trait CanFetchStorageObject {
    fn fetch_storage_object(&self, object_id: &str) -> anyhow::Result<Vec<u8>>;
}

// what implementations target
pub trait StorageObjectFetcher<Context> {
    fn fetch_storage_object(
        context: &Context,
        object_id: &str,
    ) -> anyhow::Result<Vec<u8>>;
}
```

The listing leaves out one bound of the provider trait, which the end of the next section names.

![Diagram: one trait splits into a consumer trait that callers use and a provider trait that implementations target. Two provider structs implement the provider trait, and a call through the consumer trait goes through the context's wiring, which selects one of them.](/img/consumer-provider-split.svg)

The place of `Self` is now free, and each provider takes it. `FetchS3Object` implements
`StorageObjectFetcher<Context>` for every `Context` with the right fields, and `FetchLocalObject`
does the same. The two no longer overlap, also for a type that has all the fields, because they are
implementations for two different types. These types belong to the crate that writes them, so the
orphan rule is met as well.

A component can have several methods, associated types, and constants. One provider then supplies
all of them.

## Providers as type-level names

A provider is a struct without data, and the program never creates one. It only names an
implementation. The data stays in the [context](/docs/reference/glossary#context), here `App` or
`TestApp`.

So `self` has to mean something else than usual. In `#[cgp_impl]`, `self` is the context, and `Self`
is its type. The macro rewrites both to the explicit argument and the parameter. Only the provider's
own associated types and constants keep their usual meaning. In a provider that is written without
the macro, `Self` is the provider.

## How a call finds its provider

Each application says in a [wiring](/docs/reference/glossary#wiring) table which provider it uses:

```rust
#[derive(HasField)]
pub struct App {
    pub storage_client: aws_sdk_s3::Client,
    pub bucket_id: String,
}

#[derive(HasField)]
pub struct TestApp {
    pub local_dir: String,
}

delegate_components! {
    App {
        StorageObjectFetcherComponent: FetchS3Object,
    }
}

delegate_components! {
    TestApp {
        StorageObjectFetcherComponent: FetchLocalObject,
    }
}
```

![Diagram: the wiring table has three columns, context, component key, and provider. App maps StorageObjectFetcherComponent to FetchS3Object, and TestApp maps it to FetchLocalObject. A call resolves through the table at compile time to a direct call on the selected provider.](/img/wiring-table.svg)

`StorageObjectFetcherComponent` is a type that the macro generates as the key of the component. A
table is written as an implementation of a trait, so only the compiler reads it. [Type-level
tables](../sharing-wiring/type-level-tables.md) shows how this works in plain Rust.

To see how method syntax reaches that selection, consider the two generated blanket
implementations. The consumer implementation supplies `CanFetchStorageObject` whenever the context
implements `StorageObjectFetcher` for itself:

```rust
impl<Context> CanFetchStorageObject for Context
where
    Context: StorageObjectFetcher<Context>,
{
    fn fetch_storage_object(&self, object_id: &str) -> anyhow::Result<Vec<u8>> {
        Context::fetch_storage_object(self, object_id)
    }
}
```

Satisfying `Context: StorageObjectFetcher<Context>` leads to the second implementation. It
gives a delegating type the provider trait of the type selected by its table. Here,
`DelegateComponent` represents the table entry, and its `Delegate` associated type names the
selected provider:

```rust
impl<Context, Provider> StorageObjectFetcher<Context> for Provider
where
    Provider: DelegateComponent<StorageObjectFetcherComponent>
        + IsProviderFor<StorageObjectFetcherComponent, Context, ()>,
    Provider::Delegate: StorageObjectFetcher<Context>,
{
    fn fetch_storage_object(
        context: &Context,
        object_id: &str,
    ) -> anyhow::Result<Vec<u8>> {
        Provider::Delegate::fetch_storage_object(context, object_id)
    }
}
```

For the call on `App`, both `Context` and `Provider` initially stand for `App`. In this
implementation, `Provider` names the type whose table is consulted, so its `Delegate` is
`FetchS3Object`. As long as `FetchS3Object` implements `StorageObjectFetcher<App>`, the delegation
gives `App` its own `StorageObjectFetcher<App>` implementation, which in turn supplies
`CanFetchStorageObject` through the first blanket implementation. The context stays `App`
throughout, so the final provider receives the same application value on which the caller invoked
the method.

The other bound, [`IsProviderFor`](/docs/reference/traits/wiring/is_provider_for), is the bound that
the listing of the provider trait leaves out. Provider macros generate it with
each provider's bounds, and
[Checking your wiring](./check-traits.md#the-isproviderfor-marker) explains how a check uses it to
name a missing requirement.

The listings use shorter names to keep this connection readable. In an actual expansion, the
parameters are `__Context__` and `__Provider__`, and the delegate is spelled as
`<__Provider__ as DelegateComponent<StorageObjectFetcherComponent>>::Delegate`. You can inspect the
full expansion of a concrete component with [`cargo cgp expand`](/docs/tooling/cargo-cgp/expand).

The table these implementations read is an ordinary use of Rust's trait system: a trait whose
associated type names a value for each key. [Type-level tables](../sharing-wiring/type-level-tables.md) shows that
mechanism in plain Rust, beside the value-level map it mirrors. The second implementation has the shape of a
[prototype chain](/docs/reference/glossary#prototype-chain): a type without a provider of its own asks the one its entry names, and that one may delegate in
turn, as [Prototype chains](../sharing-wiring/type-level-tables.md#prototype-chains) shows.

## What a call costs

The compiler follows this route while it compiles the program. The running program contains a direct
call of `FetchS3Object`, without a table, a lookup, or a [vtable](/docs/reference/glossary#vtable).
The one exception is a component that a context wires to `UseDyn`, to [choose a provider at
runtime](../choosing-implementations/runtime-choice.md).

The compiler follows the route only when something uses the trait. A table that names a provider
with a missing field therefore compiles, until the first call. [Checking your
wiring](./check-traits.md) shows how to find such a mistake beside the table.

## What callers see

A caller names the consumer trait, and nothing else:

```rust
pub fn fetch_profile_picture(
    app: &impl CanFetchStorageObject,
    object_id: &str,
) -> anyhow::Result<Vec<u8>> {
    app.fetch_storage_object(object_id)
}
```

The function accepts `App` and `TestApp`. The client, the bucket, and the folder do not appear in
its signature, since they are [dependencies of the implementations](./impl-side-dependencies.md).

The consumer trait is still an ordinary Rust trait. A context can implement it directly, as at the
start of this page, and needs no provider for it then. One context cannot do both for the same
trait, because the direct implementation and the one from the table would overlap.

## Where to go next

- [Impl-side dependencies](./impl-side-dependencies.md) explains how a provider keeps its needs out
  of the trait.
- [Checking your wiring](./check-traits.md) is about tables with something missing.
- [Area calculation](/docs/tutorials/area-calculation/) is a tutorial that builds the same split
  step by step, from plain functions.
- *Comparison:* [Dynamic dispatch](/docs/comparisons/dynamic-dispatch) sets the route of a call
  beside vtables and prototype chains.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
