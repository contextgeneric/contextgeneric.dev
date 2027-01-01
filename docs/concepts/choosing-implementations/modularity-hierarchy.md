---
title: 'When to use CGP, and when a plain trait is enough'
sidebar_label: 'Modularity Hierarchy'
sidebar_position: 1
slug: /concepts/modularity-hierarchy
description: 'Five ways to implement an interface in Rust, from one shared function to a provider for each application and type, and how to take the simplest that your program needs.'
---

# Modularity Hierarchy

A function that writes bytes as hexadecimal needs one implementation. An application that stores its
files in Amazon S3, and in a local folder when it is tested, needs two implementations of one
operation. [Context-Generic Programming (CGP)](/docs/) extends Rust with pluggable trait
implementations, which help in the second case and add only work in the first.

The modularity hierarchy puts the possible forms in an order, by the number of implementations that
an interface can have:

| Tier | An interface has | The form |
| --- | --- | --- |
| **1** | One implementation for all types that meet its bounds | A blanket impl, or [`#[cgp_fn]`](/docs/reference/macros/cgp_fn) |
| **2** | One for each type | A plain trait |
| **3** | Several, of which each type picks one | A component |
| **4** | Several, of which each application picks one for each type | A component with a type parameter |
| **5** | The same, and a part of an implementation can be replaced too | A provider with an inner provider |

Each tier costs more code than the one before it, or a trait of another form. Take the lowest one
that your program needs. The sections below show the tiers with one operation, which turns a value
into bytes. After them come [the choice of a tier](#choosing-a-tier) and [the alternatives to
CGP](#the-alternatives).

## Tier 1: one implementation for matching types

A [blanket implementation](/docs/reference/glossary#blanket-implementation) has one body for every
type that meets its bounds:

```rust
pub trait CanEncode {
    fn encode(&self) -> Vec<u8>;
}

impl<Value: AsRef<[u8]>> CanEncode for Value {
    fn encode(&self) -> Vec<u8> {
        self.as_ref().to_vec()
    }
}
```

A `String` and a `Vec<u8>` are both encoded as their bytes. Another implementation for one of them
would overlap with this one, and Rust refuses it.

[`#[cgp_fn]`](/docs/reference/macros/cgp_fn) writes such a trait from a function. Like the trait
above, it keeps the bounds away from the callers, and it can also read fields of the
[context](/docs/reference/glossary#context) as arguments. Neither needs any wiring. When one body is
right for every use, stop here.

## Tier 2: one implementation per type

An ordinary trait can have another body for each type:

```rust
pub trait CanEncode {
    fn encode(&self) -> Vec<u8>;
}

impl CanEncode for u32 {
    fn encode(&self) -> Vec<u8> {
        self.to_string().into_bytes()
    }
}

impl CanEncode for Vec<u8> {
    fn encode(&self) -> Vec<u8> {
        self.clone()
    }
}
```

A `u32` becomes decimal text, and a `Vec<u8>` stays as it is, wherever the trait is used. No program
can choose differently. Rust's [orphan rule](/docs/reference/glossary#orphan-rule) also decides
which crate may write an implementation.

## Tier 3: one provider per wired type

In CGP, an implementation can have a name of its own, and is then called a
[provider](/docs/reference/glossary#provider). Several providers can serve the same types, because
each of them is a type itself, and Rust sees no overlap:

```rust
#[cgp_component(SelfEncoder)]
pub trait CanEncodeSelf {
    fn encode(&self) -> Vec<u8>;
}

#[cgp_impl(new EncodeSelfAsText)]
#[uses(core::fmt::Display)]
impl SelfEncoder {
    fn encode(&self) -> Vec<u8> {
        self.to_string().into_bytes()
    }
}

#[cgp_impl(new EncodeSelfAsBytes)]
#[uses(AsRef<[u8]>)]
impl SelfEncoder {
    fn encode(&self) -> Vec<u8> {
        self.as_ref().to_vec()
    }
}
```

A `String` meets the bounds of both. Its entry in a [wiring](/docs/reference/glossary#wiring) table
says which one it uses:

```rust
delegate_components! {
    String {
        SelfEncoderComponent: EncodeSelfAsText,
    }
}
```

There is one such entry for `String` in the whole program. The crate that writes it has to own the
component, since it does not own `String`. The entry also has to name the component itself, as
above. The statements `open` and `namespace` do not work in the table of a foreign type.

### Value contexts and application contexts

In this example, the type with the table is the value itself. It is a **value context**. The type
can also stand for an application. Such an **application context** holds the settings and the
choices of a program, and the operations are about the program:

```rust
#[cgp_component(StorageObjectFetcher)]
pub trait CanFetchStorageObject {
    fn fetch_storage_object(&self, object_id: &str) -> anyhow::Result<Vec<u8>>;
}

#[cgp_impl(new FetchS3Object)]
impl StorageObjectFetcher { /* fetch the object from Amazon S3 */ }

#[cgp_impl(new FetchLocalObject)]
impl StorageObjectFetcher { /* read the object from a test's folder */ }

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

`App` and `TestApp` are two types of your own, so each has its own entry. Code that calls
`fetch_storage_object` works with both.

Most CGP code has this form. An application that wants another choice defines another context, and
the trait needs no type parameter for it. Examples are a storage service, a clock, and their
replacements in a test.

## Tier 4: one provider per target type

Now the value becomes an argument, and `Self` is the application:

```rust
#[cgp_component(Encoder)]
pub trait CanEncodeValue<Value> {
    fn encode(&self, value: &Value) -> Vec<u8>;
}
```

Each application can now choose how it encodes a `String`. `EncodeAsText` works for every type with
`Display`, and `EncodeAsHex` for every type that can be read as bytes:

```rust
delegate_components! {
    ApiServer {
        open EncoderComponent;

        @EncoderComponent.String: EncodeAsText,
    }
}

delegate_components! {
    Firmware {
        open EncoderComponent;

        @EncoderComponent.String: EncodeAsHex,
    }
}
```

A crate can write such a table when it owns the application. It needs to own neither the component
nor `String`.

There are two reasons for this form:

- **The operation needs the application beside the value.** The area of a `Rectangle` may depend on
  a scale that the application holds. With the `Rectangle` in `Self`, the code could read only the
  rectangle.
- **Applications treat one type differently,** as the two do here. This also holds for a type of
  another crate.

The form also costs more. Every application needs an entry for each type that it encodes, which
[namespaces](../sharing-wiring/namespaces.md#presets-and-per-type-dispatch) can share among several.
And the parameter has to be in the trait from the start. Adding it to an existing trait, such as
`serde::Serialize`, would break all code that uses the trait. The blog post [Try incoherent traits
on stable Rust today](/blog/incoherent-rust-today#bypassing-coherence) defines `Serialize` in both
forms, first as in tier 3 and then as in tier 4.

## Tier 5: an inner provider chosen locally

An application may want to encode a list of byte strings as hexadecimal, and a single byte string in
another way. A [higher-order provider](./higher-order-providers.md) has a parameter for the code of
its inner step:

```rust
use cgp::core::component::UseContext;

pub struct EncodeVecWith<Inner = UseContext>(pub PhantomData<Inner>);

#[cgp_impl(EncodeVecWith<Inner>)]
#[use_provider(Inner: Encoder<Item>)]
impl<Item, Inner> Encoder<Vec<Item>> {
    fn encode(&self, value: &Vec<Item>) -> Vec<u8> {
        value.iter().flat_map(|item| Inner::encode(self, item)).collect()
    }
}

delegate_components! {
    App {
        open EncoderComponent;

        @EncoderComponent.u32: EncodeAsText,
        @EncoderComponent.Vec<u32>: EncodeVecWith,
        @EncoderComponent.Vec<Vec<u8>>: EncodeVecWith<EncodeAsHex>,
    }
}
```

The entry for `Vec<u32>` names no inner provider. Each number then goes back to the table of `App`,
and is encoded as text. The entry for `Vec<Vec<u8>>` names `EncodeAsHex` for its items, whatever the
table says about a `Vec<u8>` elsewhere.

## A choice while the program runs

In all five tiers, the compiler makes the choice. When a configuration file or a test decides, a
component with [`#[derive_dyn]`](/docs/reference/attributes/derive_dyn) can take its provider from a
field of the application. One context then serves every choice. Each call of this component goes
through a [vtable](/docs/reference/glossary#vtable), and the application needs the settings of every
provider that it may choose. [Choosing a provider at runtime](./runtime-choice.md) explains this
form, which works with tiers 3 and 4.

## Choosing a tier

Two questions lead to the tier. First, is the operation about a value, or about the application?
Second, if it is about a value, does it need the application too, or do applications treat the value
differently?

| The case | The form | Tier |
| --- | --- | --- |
| One implementation is enough | A function, a blanket impl, or `#[cgp_fn]` | 1 |
| Each type has its own, and nothing else would use it | A plain trait | 2 |
| The operation is about the application, such as sending an email | A component on the application | 3 |
| The operation is about a value, and the trait has to keep its form | A component on the type of the value | 3 |
| The operation is about a value, and the answer to the second question is yes | A component with a type parameter | 4 |
| One step inside an implementation has to differ from the rest of the application | A provider with an inner provider | 5 |
| The choice is known only when the program runs | `#[derive_dyn]` | 3 or 4 |

A test alone does not ask for tier 4. `App` and `TestApp` already choose different providers in tier
3.

A context can also implement the trait of a component directly, as it implements any Rust trait. Do
this for code that only one context will ever use, and keep providers for code that several share.

## The alternatives

CGP is one of several ways to vary an implementation. Each of these is the better one in some cases:

| Alternative | It is better when | CGP helps when |
| --- | --- | --- |
| **Plain traits and generics** | One implementation is enough, or one for each type. | Several have to exist for the same types, or a requirement of the implementation would spread through the signatures of its callers. |
| **A method on your struct** | The code belongs to this struct alone. | Another application uses the code too, or a wrapper extends it. |
| **An enum and a `match`** | The cases are few, and one place handles them. | Several operations or several enums share the cases, and each case needs a provider of its own. [`#[derive_dispatch]`](./dispatching.md) wires them. |
| **`dyn Trait`** | A collection holds values of different types, or the program loads code that it was not built with. | The choice is fixed in each program, or it is made among providers that the program contains. `#[derive_dyn]` serves the second case, and each provider still gets its settings and its error type from the application. |
| **A dependency-injection library** | Its scopes and its creation of objects on demand fit the application. | Choices made and checked by the compiler are enough. [Builder functions](../application-code/application-builders.md) create the parts of the application. |
| **A library for generic data,** such as `frunk` | Code over the fields of a struct is all that you need. | This code is part of a program that chooses implementations as well. |
| **A macro of your own** | It writes one narrow pattern. | It would have to write helper traits and marker types, as CGP does. |

A `match` and `dyn Trait` also work inside a CGP program. A context can have a field of the type
`Box<dyn Trait>`, and a provider can contain a `match`.

## Where CGP does not help

- **Plugins.** The wiring is fixed when the program is built, and so is the set of providers that
  `#[derive_dyn]` can choose from. Code that arrives later needs `dyn Trait` and a way to load it.
- **One implementation.** A table with a single possible entry tells a reader nothing. Start with a
  function or a plain trait, and add a component when a second implementation exists.
- **A choice that must not vary.** All users of a map have to agree on the order of its keys. One
  `Ord` for the whole program guarantees this, and a choice for each application would break it.

## If you have only one application

Without a second application, the choice between providers has little use. CGP can still help with
other needs:

- **Errors and logs:** functions can raise errors and log without naming a library. The application
  names the library once, as [Modular error handling](../application-code/modular-error-handling.md)
  and [Modular logging](../application-code/modular-logging.md) show.
- **Tests:** a context for tests is a second application, and can replace a service by a local one.
- **Types of other crates:** your application can choose a provider for a foreign type, also when
  the component belongs to another crate. With a plain trait, one of the two has to be yours.
- **Short signatures:** a provider states what it needs, and its callers do not repeat it.

Many of these need only `#[cgp_fn]` and no table. If you have none of them, use a plain function. A
need that may come some day is no reason to add wiring now.

A context for each combination of settings is not needed either. Use a separate type where the
compiler should keep two things apart, such as a test client and a real one. Other settings can be
fields, enums, or type parameters of one context.

## What it costs

- **Reading:** to find the code behind a call, a reader looks up the provider in the table of the
  context. Wrappers and shared tables add steps.
- **More declarations:** a component adds a trait for its providers and a key for the table, and
  each context adds its entries.
- **Error messages:** the compiler's messages about wiring are long, and name generated types. A
  [`check_components!`](/docs/reference/macros/check_components) beside the table reports a mistake
  where it was made. `cargo cgp check` leads with the root cause for the classes it recognizes, and
  the tool does not yet reshape every class. Its [documentation](/docs/tooling/cargo-cgp/) shows
  what it covers.
- **Compile time:** macros, trait resolution, and
  [monomorphization](/docs/reference/glossary#monomorphization) are more work for the compiler.
  Measure the effect in your own program.
- **Learning:** the terms and the generated code take time to learn. CGP's [agent
  skill](/docs/ai/skills/) helps a coding assistant to explain a provider, or to follow the wiring.
  Someone still has to review the result.

The choice itself costs nothing when the program runs. Apart from a component with `UseDyn`, each
call goes directly to the chosen provider.

## Where to go next

- [Bypassing coherence](../core-ideas/coherence.md) explains why Rust allows one implementation for
  each type, and how providers avoid the conflict.
- [Consumer and provider traits](../core-ideas/consumer-and-provider-traits.md) shows what a
  component generates.
- [Swap a storage backend](/docs/tutorials/storage-backend) builds a program with an application
  context and a context for tests.
- *Comparison:* [Type classes](/docs/comparisons/type-classes) sets these choices beside the
  instances of Haskell, Agda, and Lean.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
