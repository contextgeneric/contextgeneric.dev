---
title: 'Blanket implementations: why Rust rejects overlapping ones'
sidebar_label: 'Bypassing coherence'
sidebar_position: 1
slug: /concepts/coherence
description: 'Why Rust rejects overlapping blanket implementations, and how CGP lets each context record one provider choice without repealing coherence.'
---

# Bypassing coherence

A `String` can be printed, and it can also be read as bytes. A library that encodes values could
offer a generic implementation for each of the two properties. Rust refuses a program that has both,
because it allows at most one implementation of a trait for each type. This rule is called
**coherence**.

[Context-Generic Programming (CGP)](/docs/) extends Rust with pluggable trait implementations: both
encoders exist under names of their own, and each type picks one. CGP does this within the rule.
What the rule protects is therefore the first thing to see.

## Traits as dependency injection

Consider a function that formats a value. To request the formatting behavior it needs, the
function only has to name `Display` in a bound:

```rust
use core::fmt::{self, Display, Formatter};

pub fn describe<T: Display>(value: &T) -> String {
    format!("{value}")
}
```

Calling `describe(&42)` supplies the value, while the compiler finds the `Display` implementation
for `i32`. The caller never names or passes that implementation, so ordinary Rust already offers a
form of dependency injection.

The selected implementation can have dependencies of its own. A pair, for example, can implement
`Display` by asking each of its fields to format itself:

```rust
struct Pair<A, B>(A, B);

impl<A: Display, B: Display> Display for Pair<A, B> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.0, self.1)
    }
}
```

When `describe(&Pair("foo", 42u32))` requires `Pair<&str, u32>: Display`, Rust finds the pair
implementation and follows its bounds to `&str: Display` and `u32: Display`. The `describe`
function still needs only `T: Display`, because the field requirements belong to the pair's
implementation.

That separation keeps implementation details out of generic callers: an implementation can gain a
dependency while its callers keep their existing bounds, provided the concrete types still satisfy
the full chain.

## The coherence guarantee

As Rust follows these dependencies, each lookup must have a consistent answer wherever it occurs
in the program. Coherence provides that guarantee: for a given trait, its type arguments, and an
implementing type, there can be at most one applicable implementation.

Rust enforces this partly through the **overlap rule**, which rejects implementations that could
apply to the same type. For example, an encoding trait might offer one
[blanket implementation](/docs/reference/glossary#blanket-implementation) for printable values
and another for values that expose bytes:

```rust
pub trait CanEncode {
    fn encode(&self) -> Vec<u8>;
}

// Legal on its own.
impl<T: Display> CanEncode for T {
    fn encode(&self) -> Vec<u8> { self.to_string().into_bytes() }
}

// error[E0119]: conflicting implementations of trait `CanEncode`
impl<T: AsRef<[u8]>> CanEncode for T {
    fn encode(&self) -> Vec<u8> { self.as_ref().to_vec() }
}
```

Both bounds hold for `String`, so Rust would have two answers for `String: CanEncode`. Each
implementation is valid on its own, but a call site would have no way to choose between them, so the
compiler rejects the pair.

Overlap can also arise when unrelated crates define implementations independently. The
**orphan rule** prevents those crates from supplying conflicting implementations for the same
foreign trait and type. For a trait without type parameters, either the trait or the implementing
type must be local to the crate defining the implementation. Since both `Display` and `Vec<u8>`
come from the standard library, the following implementation is rejected:

```rust
// error[E0117]: only traits defined in the current crate can be implemented
//               for types defined outside of the crate
impl Display for Vec<u8> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result { /* ... */ }
}
```

A local type among a trait's parameters can allow further implementations, in cases the [Rust
Reference](https://doc.rust-lang.org/reference/items/implementations.html#orphan-rules) specifies.
Together, the orphan and overlap rules keep trait resolution consistent as crates are combined into
a program.

## What the guarantee costs

For `CanEncode`, keeping one answer means choosing which of the overlapping blanket implementations
to offer. Several blanket implementations can coexist when Rust can establish that they do not
overlap, but the bounds above do overlap. Even an author who knows which behavior each type should
get has no way to record those choices in the trait.

In ordinary Rust, a newtype can express a distinct choice by wrapping the value in a locally defined
type. That wrapper satisfies the orphan requirement for a foreign trait such as `Display`, though
its implementations must still avoid overlap. Its name can also make the different behavior
explicit. In exchange, callers must use the wrapper, and operations on the underlying value may need
forwarding methods or trait implementations.

Another way to express the choice is to name each implementation with a helper type. Each helper
implements a trait parameterized by the data type, so several helpers can accept the same data.
CGP builds on this pattern and adds wiring that connects ordinary method calls to the chosen
helper.

## Provider traits

The interface callers use can stay `CanEncode`, which CGP calls the **consumer trait**:

```rust
use cgp::prelude::*;

#[cgp_component(Encoder)]
pub trait CanEncode {
    fn encode(&self) -> Vec<u8>;
}
```

The `#[cgp_component]` macro also generates a **provider trait**, `Encoder<Context>`. Because the
value's type moves into the `Context` parameter, the implementing type is free for a provider
struct, and a separate struct for each implementation lets the original `Display` and `AsRef<[u8]>`
bounds describe two providers. The byte-based provider here encodes as hexadecimal, so the two
outputs differ visibly:

```rust
#[cgp_impl(new EncodeAsText)]
#[uses(Display)]
impl Encoder {
    fn encode(&self) -> Vec<u8> { self.to_string().into_bytes() }
}

#[cgp_impl(new EncodeAsHex)]
#[uses(AsRef<[u8]>)]
impl Encoder {
    fn encode(&self) -> Vec<u8> {
        self.as_ref()
            .iter()
            .flat_map(|byte| format!("{byte:02x}").into_bytes())
            .collect()
    }
}
```

The `new` argument declares the `EncodeAsText` and `EncodeAsHex` structs. Inside `#[cgp_impl]`,
`&self` still refers to the value being encoded, and `#[uses(Display)]` requires that value's type
to implement `Display`. The macro turns the receiver into an explicit context argument in the
generated provider implementation.

The resulting Rust implementations have different `Self` types: `EncodeAsText` implements
`Encoder<Context>` where `Context: Display`, while `EncodeAsHex` implements it where
`Context: AsRef<[u8]>`. A context can satisfy both bounds without making the implementations
overlap, because each is implemented for a different provider struct.

Since `String` satisfies both bounds, both providers can encode the same value. Calling them
explicitly makes the two choices visible before wiring selects either one:

```rust
let value = String::from("hi");

assert_eq!(<EncodeAsText as Encoder<String>>::encode(&value), b"hi");
assert_eq!(<EncodeAsHex as Encoder<String>>::encode(&value), b"6869");
```

The provider struct also gives its crate a local implementing type, so the crate can supply a
provider even when both the trait and the context type are defined elsewhere. Distinct provider
types avoid overlap, and local ownership satisfies the orphan rule, so the generated code follows
both coherence rules. The same split also lets CGP express the *incoherent traits* proposed for Rust
in 2026, whose implementations may overlap. The blog post [Try incoherent traits on stable Rust
today](/blog/incoherent-rust-today#incoherent-traits) shows the translation.

## Selecting one provider for each type {#coherence-comes-back-one-type-at-a-time}

Naming a provider at the call site makes the choice explicit, but ordinary `value.encode()` calls
still need a single implementation. A wiring table records that choice for each value type:

```rust
delegate_components! { String  { EncoderComponent: EncodeAsText } }
delegate_components! { Vec<u8> { EncoderComponent: EncodeAsHex  } }
```

Rust's rule still holds, but the choice now lives in the wiring: coherence is scoped to each
provider type, and each value type names one of them. The table itself is a set of trait
implementations the compiler looks up, which [Type-level tables](../sharing-wiring/type-level-tables.md) explains.

![Diagram: both blanket impls match String, so Rust rejects the second with E0119. CGP gives each encoder its own provider type, so String is wired to EncodeAsText and Vec of bytes to EncodeAsHex, and both impls coexist while each value type names one provider.](/img/coherence-scoped.svg)

With these entries, `value.encode()` uses `EncodeAsText` for a `String` and `EncodeAsHex` for a
`Vec<u8>`. The string `"hi"` therefore encodes as `b"hi"`, while the byte vector `b"hi".to_vec()`
encodes as `b"6869"`. Callers can use the `CanEncode` consumer trait and leave provider selection
to the wiring.

Ownership determines which crate can record that choice. Here, `EncoderComponent` is generated
in the crate defining `CanEncode`, so that crate can wire it onto foreign types such as `String`
and `Vec<u8>`. A downstream crate cannot independently wire that foreign key onto those foreign
types, and a second conflicting entry for a type and component remains an error. The result is
one choice per value type across the program.

An entry records a choice, and does not yet show that it works. [Checking your
wiring](./check-traits.md) explains how to let the compiler look at the table.

## The limits of the choice

- **A value type has one choice in the whole program.** Two applications that want to encode a
  `String` in different ways need [application
  contexts](/docs/reference/glossary#application-context) of their own, as [Modularity
  Hierarchy](../choosing-implementations/modularity-hierarchy.md) shows.
- **The choice exists only for components.** An existing trait such as `Ord` still has one
  implementation for each type, and the collections of the standard library still use it.
- **A table cannot have a general entry and an exception.** An entry for every `Vec<T>` conflicts
  with one for `Vec<u8>`, by the same rule on overlap.

## Where to go next

- [Modularity Hierarchy](../choosing-implementations/modularity-hierarchy.md) helps you decide how
  much choice a program needs, and when a plain trait is enough.
- [Consumer and provider traits](./consumer-and-provider-traits.md) follows a method call to its
  provider.
- *Blog post:* [Try incoherent traits on stable Rust today](/blog/incoherent-rust-today) applies the
  idea to the traits that were proposed for Rust in 2026. The [RustLab 2025
  talk](/blog/rustlab-2025-coherence) is a longer account of coherence.
- *Comparison:* [Traits without coherence](/docs/comparisons/traits-without-coherence) shows how
  Cairo, Scala, OCaml, and Haskell choose among several implementations.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
