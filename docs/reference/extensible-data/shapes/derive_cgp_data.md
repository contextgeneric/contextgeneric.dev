---
title: '#[derive(CgpData)] — all data derives in one'
description: 'Let generic code list the fields of a Rust struct or enum, build it field by field, and match it: the tags, the variants it takes, and its limits.'
sidebar_label: '#[derive(CgpData)]'
sidebar_position: 1
slug: /reference/derives/derive_cgp_data
---

# `#[derive(CgpData)]`

`#[derive(CgpData)]` gives a struct or an enum everything in [derives and shapes](./index.md). Code
in [Context-Generic Programming (CGP)](/docs/) can then list its fields or variants, build it step
by step, and take it apart:

```rust
use cgp::prelude::*;

#[derive(CgpData)]
pub struct Person {
    pub first_name: String,
    pub last_name: String,
}

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Rectangle(Rectangle),
}

pub struct Circle {
    pub radius: f64,
}

pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}
```

## Forms

The derive takes no arguments. The type may have generic parameters, lifetimes, and a `where`
clause. A struct without fields and an enum without variants are accepted, and a union is not.

### Names of fields and variants

Generic code names a field or a variant by a type:

| In the type | Its name |
| --- | --- |
| A field `first_name`, or a variant `Circle` | `Symbol!("first_name")`, `Symbol!("Circle")` |
| A field `r#type` | `Symbol!("type")` |
| The first field of a tuple struct | `Index<0>` |

### Variants

A variant holds one unnamed field, or nothing. `Closed`, `Closed()`, and `Closed {}` all have the
payload [`Nil`](../../type-level/nil.md). Another variant is refused:

```text
error: the variant `Rect` holds named fields, but a variant holds one unnamed field or none; move the fields into a payload struct, as `Rect(Rect)`
```

[`#[derive(HasFields)]`](./derive_has_fields.md) alone takes every variant.

### The parts

`CgpData` combines smaller derives, which a type can also have alone:

| Derive | On | Gives |
| --- | --- | --- |
| [`HasField`](../../fields/derive_has_field.md) | a struct | Each field by its name |
| [`HasFields`](./derive_has_fields.md) | both | The list of all fields or variants |
| [`BuildField`](./derive_build_field.md) | a struct | The builder |
| [`ExtractField`](./derive_extract_field.md) | an enum | The match, variant by variant |
| [`FromVariant`](./derive_from_variant.md) | an enum | A constructor for each variant by its name |

It also gives the wiring of the next section, which only `CgpData`,
[`CgpRecord`](./derive_cgp_record.md), and [`CgpVariant`](./derive_cgp_variant.md) have.

## Wiring of an unfinished struct

A struct that is still being built uses the [wiring](/docs/reference/glossary#wiring) of the
finished one. Here `App` lacks its `port`, and can already greet:

```rust
use cgp::core::field::traits::{BuildField, HasBuilder};
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) -> String {
        format!("Hello from {name}!")
    }
}

#[derive(CgpData)]
pub struct App {
    pub name: String,
    pub port: u16,
}

delegate_components! {
    App {
        GreeterComponent: GreetHello,
    }
}

pub fn greet_early() -> String {
    App::builder()
        .build_field(PhantomData::<Symbol!("name")>, "the server".to_owned())
        .greet()
}
```

This is how a [builder function](../builder-functions/index.md) raises an error or writes a log
before the application is complete. Some things are still missing at that point:

- **A field that is not set.** Without the `name`, the call fails with `[CGP-E001]`:
  ``field `name` of `App` is not set``.
- **A trait that `App` implements directly,** as with `impl CanGreet for App`. [`cargo cgp
  check`](/docs/tooling/cargo-cgp/check) reports such a call as
  ``missing wiring for `GreeterComponent` on `App` ``. Write a provider with `#[cgp_impl]` in place
  of the direct impl, and wire it.
- **A provider that is written for `App` alone,** as with `impl Greeter<App> for GreetApp`.
- **A provider in a field,** as for [`UseDyn`](../../runtime-choice/use_dyn.md). Its type names the
  finished `App`.

The same wiring holds for an enum while it is matched.

## Expansion

The output is that of the parts, whose pages show it. For the wiring, each partial type gets two
impls that send every component to the type itself:

```rust
impl<__F0__: MapType, __F1__: MapType, __Component__> DelegateComponent<__Component__>
    for __PartialPerson<__F0__, __F1__>
{
    type Delegate = Person;
}

impl<__F0__: MapType, __F1__: MapType, __Component__, __Context__, __Params__: ?Sized>
    IsProviderFor<__Component__, __Context__, __Params__> for __PartialPerson<__F0__, __F1__>
where
    Person: IsProviderFor<__Component__, __Context__, __Params__>,
{
}
```

## Errors

**Some correct types are refused.** The partial type is a copy of yours with more parameters, and
some parts of a definition are wrong in the copy. These are open bugs, which `BuildField` and
`ExtractField` have as well:

| In your type | Error | Write instead |
| --- | --- | --- |
| `struct Page<T = u32>` | `generic parameters with a default must be trailing` | The parameter without a default |
| `next: Option<Box<Self>>` | `E0308` that names `__PartialNode` | The name of the type, `Option<Box<Node>>` |
| `enum Code { A = 1, B = 2 }` | `E0732`, which asks for a `#[repr]` that does not help | The enum without the numbers |
| An enum `Shape` beside a struct `RefShape` | `E0428` on `__PartialRefShape` | One of them in another module |
| A constant `tag` or `_tag` in the same module | `E0308` | Another name for the constant |

**A lint can fire on the partial type,** which does not get your `#[allow(..)]`. Put the `#[allow]`
on the module.

**The partial type has none of your other derives.** So `assert_eq!` on the result of
`extract_field` fails with `E0369`. Compare its `.ok()`.

**These types do not work either:**

- **A type with a `Drop` impl,** unless each field is `Copy` (`E0509`). Move the resource into a
  type of its own that has the `Drop` impl.
- **A field without a size,** such as `[u8]` (`E0277`). Put it into a `Box`.
- **An enum with an empty variant in a `no_std` crate,** when `Box` is not in scope. Write
  `extern crate alloc; use alloc::boxed::Box;`.

### Wide types

A type with more than about 120 fields or variants passes the depth that Rust allows for a type. The
message is an `E0320` or ``reached the recursion limit``, and `#![recursion_limit = "256"]` in the
crate helps.

Wide enums also compile slowly. In one measurement of `cargo check`, an enum took 0.7 seconds with
25 variants, 5.7 with 60, and 23 with 100. A struct with 120 fields took 3.4. Group the variants in
smaller enums, or derive only the part that you need.

Source:
[`cgp_data/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/cgp_data)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
