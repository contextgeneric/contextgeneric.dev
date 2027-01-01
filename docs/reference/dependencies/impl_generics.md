---
title: '#[impl_generics] — a type callers never name'
description: 'Give the body of a CGP function a type parameter that the compiler reads from a field of the context, so the trait and its callers stay free of it.'
sidebar_label: '#[impl_generics]'
sidebar_position: 5
slug: /reference/attributes/impl_generics
---

# `#[impl_generics]`

`#[impl_generics(..)]` adds a type parameter to the impl that [`#[cgp_fn]`](../functions/cgp_fn.md)
generates in [Context-Generic Programming (CGP)](/docs/), and [not to its
trait](./index.md#needs-and-promises). The type of a field decides the parameter.

```rust
use core::fmt::Display;

use cgp::prelude::*;

#[cgp_fn]
#[impl_generics(Name: Display)]
pub fn greet(&self, #[implicit] name: &Name) -> String {
    format!("Hello, {name}!")
}

#[derive(HasField)]
pub struct Person {
    pub name: String,
}

#[derive(HasField)]
pub struct Robot {
    pub name: u32,
}
```

Both structs have the method `greet`. The compiler takes `Name` as `String` for a `Person`, and as
`u32` for a `Robot`. Other functions can use `greet` with `#[uses(Greet)]`, and never mention the
type. As a parameter of the function, `Name` would stand on the trait, and each of them would have
to repeat it.

## Forms

The attribute takes a list of parameters with their bounds, as in the `<..>` of an `impl`. It also
stands below [`#[cgp_module]`](../functions/cgp_module.md), for all functions of the module.

**A field has to decide each parameter.** The argument `name: &Name` decides `Name`, and
`items: &Vec<T>` decides `T`. A constant works as well, as `#[impl_generics(const N: usize)]` with
`data: &[u8; N]`. A bound that fixes the type of a trait has the same effect, as
`Self: IntoIterator<Item = Item>` does for `Item`.

A field of such a type can be [the source of another
argument](../fields/implicit.md):

```rust
#[cgp_fn]
#[impl_generics(Config, Database)]
pub fn database_url(
    &self,
    #[implicit] config: &Config,
    #[implicit(in config)] database: &Database,
    #[implicit(in database)] host: &str,
) -> String {
    format!("db://{host}")
}
```

The function reads `config.database.host` from any type with these fields, and names none of the
types between.

**The signature cannot name the parameter,** because the trait does not have it. For a type in a
return value, or one that several traits agree on, use an [abstract
type](../abstract-types/index.md). For a type that the caller chooses, use a parameter of the
function.

A provider does not need the attribute. It declares the parameter on its impl, as in
`impl<Name: Display> Greeter`.

## Expansion

```rust
pub trait Greet {
    fn greet(&self) -> String;
}

impl<__Context__, Name: Display> Greet for __Context__
where
    Self: HasField<Symbol!("name"), Value = Name>,
{
    fn greet(&self) -> String {
        let name: &Name = HasField::get_field(self, PhantomData::<Symbol!("name")>);

        format!("Hello, {name}!")
    }
}
```

`Value = Name` decides the parameter. Parameters of the function itself stand in front of `Name`.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html), the argument
of the attribute is:

```text
ImplGenericsArgs -> ( GenericParam ( `,` GenericParam )* `,`? )?
```

Rust refuses a default here, as in `T = u32`.

## Errors

**A parameter that no field decides:**

```text
error[E0207]: the type parameter `Name` is not constrained by the impl trait, self type, or predicates
```

Read a field whose type has the parameter.

**A parameter in the signature.** A return type `Db` fails with `E0425`, and `Db::Row` with `E0433`,
``cannot find type `Db` in this scope``, although the attribute declares `Db`. The compile-errors
page [explains the message](../errors.md#a-name-the-generated-code-cannot-see).

**A parameter with the name of the trait.** `fn count` generates a trait `Count`. With
`#[impl_generics(Count: Display)]`, the parameter hides it, and the error is `E0404`,
``expected trait, found type parameter `Count` ``. Rename the parameter.

Source:
[`function.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/macros/cgp-macro-core/src/types/attributes/function.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
