---
title: 'Keep provider dependencies out of the caller interface'
sidebar_label: 'Impl-side dependencies'
sidebar_position: 3
slug: /concepts/impl-side-dependencies
description: 'How a provider keeps its trait, value, and type requirements out of the caller interface, and how CGP checks them when a context selects the provider.'
---

# Impl-side dependencies

A generic function that greets needs a name, so it asks for one in its bounds:

```rust
pub trait HasName {
    fn name(&self) -> &str;
}

pub fn greet<Context>(context: &Context) -> String
where
    Context: HasName,
{
    format!("Hello, {}!", context.name())
}
```

Every generic function that calls `greet` needs this bound too:

```rust
pub fn greet_twice<Context>(context: &Context) -> String
where
    Context: HasName,
{
    format!("{} {}", greet(context), greet(context))
}
```

`greet_twice` never reads the name. It repeats `HasName` only because `greet` needs it, and so does
each generic function above it. When `greet` gets another requirement, all of them change.

[Context-Generic Programming (CGP)](/docs/) keeps such requirements with the implementation. Callers
ask for the operation alone. A requirement that the interface does not show is called an **impl-side
dependency**.

## Moving the requirement onto the implementation

A trait instead lets the caller request the greeting operation itself, and its [blanket
implementation](/docs/reference/glossary#blanket-implementation) can supply that operation for
contexts that provide a name:

```rust
pub trait CanGreet {
    fn greet(&self) -> String;
}

impl<Context> CanGreet for Context
where
    Context: HasName,
{
    fn greet(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}
```

Here, the `HasName` bound belongs to the implementation. Since `CanGreet` does not require it as a
[supertrait](/docs/reference/glossary#supertrait), the caller can ask for `CanGreet` alone:

```rust
pub fn greet_twice<Context>(context: &Context) -> String
where
    Context: CanGreet,
{
    format!("{} {}", context.greet(), context.greet())
}
```

When a concrete type uses this blanket implementation, the compiler still checks `HasName`.
That check makes `CanGreet` available for the type, but the implication only runs one way: a caller
bounded by `CanGreet` cannot use `name()` through that bound. If it needs the name too, it must
establish `HasName` as well.

Keeping the requirement on the implementation also limits how far a change must reach. If the
greeting later needs another dependency, its implementation can add a bound while `greet_twice`
keeps `Context: CanGreet`. The concrete contexts must satisfy the new bound, so some may stop
compiling even though the generic caller's signature stays the same.

A [supertrait](/docs/reference/glossary#supertrait) is the opposite of this. In
`trait CanGreet: HasName`, the name belongs to the interface. Every caller may then use `name()`,
and the author of the trait cannot remove it without breaking them.

All of this is ordinary Rust. CGP adds a short form: [`#[cgp_fn]`](/docs/reference/macros/cgp_fn)
writes the trait and the implementation from one function. With a component, several implementations
can exist, each with needs of its own.

## Providers with different requirements

For object storage, the useful requirements depend on where the objects live. An S3 provider needs
a client and a bucket, while a local provider needs a folder. Each provider can request its own
getter trait without adding that requirement to the shared interface:

```rust
use cgp::prelude::*;

#[cgp_component(StorageObjectFetcher)]
pub trait CanFetchStorageObject {
    fn fetch_storage_object(&self, object_id: &str) -> anyhow::Result<Vec<u8>>;
}

#[cgp_impl(new FetchS3Object)]
#[uses(HasS3Bucket)]
impl StorageObjectFetcher {
    fn fetch_storage_object(&self, object_id: &str) -> anyhow::Result<Vec<u8>> {
        // fetch `object_id` from `self.bucket_id()` via `self.storage_client()`
    }
}

#[cgp_impl(new FetchLocalObject)]
#[uses(HasLocalDir)]
impl StorageObjectFetcher {
    fn fetch_storage_object(&self, object_id: &str) -> anyhow::Result<Vec<u8>> {
        Ok(std::fs::read(format!("{}/{object_id}", self.local_dir()))?)
    }
}
```

Each `#[uses]` attribute adds a context bound to its provider's implementation. The bound
`HasS3Bucket` supplies `storage_client() -> &aws_sdk_s3::Client` and `bucket_id() -> &str`, while
`HasLocalDir` supplies `local_dir() -> &str`. The S3 request is omitted here, while the local body
reads the object from the folder that its getter returns.

Those getter requirements stay with the providers, so a caller can use either behavior through
`CanFetchStorageObject` alone:

```rust
pub fn load_picture<Context>(context: &Context) -> anyhow::Result<Vec<u8>>
where
    Context: CanFetchStorageObject,
{
    context.fetch_storage_object("alice.png")
}
```

A production `App` can select `FetchS3Object`, while a `TestApp` selects `FetchLocalObject`. Each
context represents an application and supplies the dependencies of the provider it chose, so
`load_picture` accepts both with the same bound. Because the test context selects the local
provider, it needs only the folder and no S3 client.

## Traits, values, and types {#the-three-things-an-implementation-can-ask-for}

The storage providers ask the context for behavior through getter traits, but other implementations
may need a field value or a type choice instead. CGP expresses these dependencies with attributes
that generate ordinary Rust bounds:

- **Traits:** `#[uses(Trait)]` requires the context to implement a trait. It accepts ordinary
  Rust traits such as `AsRef<[u8]>` as well as CGP consumer traits.
- **Values:** An `#[implicit]` argument reads a field from the context and generates the field-access
  requirement on the implementation.
- **Types:** `#[use_type(Trait.Type)]` names an associated type chosen by the context and adds the
  bound needed to use it. A type used in a public signature also needs to be available through
  the interface.

For the greeting example, an implicit argument can request the name value directly from the
context while keeping it out of the public method signature:

```rust
#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetByName)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) -> String {
        format!("Hello, {name}!")
    }
}
```

The macro turns `name` into a field-access requirement on `GreetByName`'s implementation and a
local binding in its body. It removes the argument from the public signature, so callers still
use `greet()` without supplying a name. The compiler checks that the context supports the access;
the value is read when the method runs. [Implicit arguments](./implicit-arguments.md) explains
how the field name, type, and borrowing determine that requirement.

## A type in the interface

A type can be hidden in the same way, as long as no signature of the trait names it. Examples are
the runtime and the database handle that a provider uses inside a method.

An error type is different. A method that returns a `Result` shows the error to its callers, so the
choice of the type belongs to the interface. Callers still need no type parameter for it, because
the context chooses the type once, for all its components. [Abstract types](./abstract-types.md)
explains how.

## The limits of hiding

- **The trait does not say what an implementation needs.** To give a context a provider, you have to
  look at the provider itself, or let the compiler tell you what is missing.
- **A new requirement still reaches the contexts.** The signatures of generic callers stay the same,
  and a context that lacks the new field no longer compiles.
- **The compiler looks at the requirements late.** It does so when something uses the trait.
  [Checking your wiring](./check-traits.md) moves this to the place where the context chooses the
  provider.

## Where to go next

- [Implicit arguments](./implicit-arguments.md) has the rules for values that come from the context.
- [Abstract types](./abstract-types.md) is about types that the context chooses.
- [Dependencies](/docs/reference/dependencies) in the reference says which attribute to use for
  which need.
- *Comparison:* [Dependency injection](/docs/comparisons/dependency-injection) sets this beside
  constructor parameters and containers.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
