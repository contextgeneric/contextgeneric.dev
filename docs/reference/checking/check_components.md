---
title: 'check_components! — check the wiring'
description: 'Make the compiler check that a CGP type has what its providers need: parameters, lists, generic types, single providers, and entries that check nothing.'
sidebar_label: 'check_components!'
sidebar_position: 1
slug: /reference/macros/check_components
---

# `check_components!`

`check_components!` [checks](./index.md) that a type can use the components that you list, in
[Context-Generic Programming (CGP)](/docs/).

```rust
use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_impl(new RectangleArea)]
impl AreaCalculator {
    fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }
}

#[derive(HasField)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

delegate_components! {
    Rectangle {
        AreaCalculatorComponent: RectangleArea,
    }
}

check_components! {
    Rectangle {
        AreaCalculatorComponent,
    }
}
```

Without the field `height`, the last block would fail, with the error at `AreaCalculatorComponent`.

## Forms

A call has one table or several, one after another without a comma. Each table names a type, and the
keys of its components in braces.

### Parameters

If the trait of a component has type parameters, write the types to check behind a colon. Several
parameters of one trait stand in parentheses, and brackets hold a list of checks:

```rust
check_components! {
    App {
        AreaCalculatorComponent: [Rectangle, Circle],
        ScalerComponent: (Rectangle, f64),
        [AreaCalculatorComponent, PerimeterCalculatorComponent]: Triangle,
    }
}
```

With a list on both sides, each component is checked with each type. These forms work too:

- **A parameter for any type,** as `AreaCalculatorComponent: <T> Vec<T>`.
- **A lifetime of the trait** as [`Life<'a>`](../type-level/life.md), as in
  `ReferenceGetterComponent: <'a> (Life<'a>, str)`.
- **`Self`** for the type that the table names.
- **An associated type,** as `<App as HasShape>::Shape`, through a type alias. The macro reads a `<`
  as the start of parameters. Parentheses around the type work too, but rustc warns about them, and
  its fix breaks the check.

### Generic types

A generic type declares its parameters in front, and can have a `where` clause:

```rust
check_components! {
    <T> Stack<T>
    where
        T: Clone,
    {
        ShowerComponent: T,
    }
}
```

### The name of the check

The macro generates a trait, which is called `__Check` with the name of the type, as
`__CheckRectangle`. `#[check_trait(Name)]` sets another name. You need it in two cases:

- **Two tables in one module have types of the same name,** or the same type. Otherwise, the second
  table fails with `E0428`.
- **The type is not a plain name,** as `&'a Rectangle`. Otherwise, the table fails with
  `expected identifier`.

```rust
check_components! {
    #[check_trait(CheckBorrowedRectangle)]
    <'a> &'a Rectangle {
        AreaCalculatorComponent,
    }
}
```

### Single providers: `#[check_providers]` {#checking-each-provider-instead-of-the-context}

With `#[check_providers(..)]`, the macro asks whether each provider in the list would serve the
type. The table of the type does not matter here. `Room` needs a field for each of two providers, of
which one wraps the other:

```rust
check_components! {
    #[check_trait(CheckAreaProviders)]
    #[check_providers(RectangleArea, ScaledArea<RectangleArea>)]
    Room {
        AreaCalculatorComponent,
    }
}
```

This shows which provider lacks something. Without the field `scale` in `Room`, the error stands at
`ScaledArea<RectangleArea>`. Without `height`, `cargo cgp check` marks `RectangleArea` alone. rustc
marks both, since the wrapper needs the other provider.

Use the same form for a [`UseDyn`](../runtime-choice/use_dyn.md) field. A check of the component
only looks at the field, and not at the providers that it may hold.

### Entries that check nothing

These entries compile, and do not check what they seem to:

| Entry | What it checks | Write instead |
| --- | --- | --- |
| `AreaCalculatorComponent`, for a trait with a type parameter | The type `()`, which passes if the provider takes every type | `AreaCalculatorComponent: Rectangle` |
| `EncoderComponent: [u8]` | `u8`, since brackets are a list | `EncoderComponent: [[u8]]` |
| `AreaCalculatorComponent: []` | The type `()`, as without the colon | The types, or no entry |
| `[]: Rectangle` | Nothing | The components |

## Expansion

A table becomes a private trait, and an empty impl for each check:

```rust
trait __CheckRectangle<__Component__, __Params__: ?Sized>:
    CanUseComponent<__Component__, __Params__>
{
}

impl __CheckRectangle<AreaCalculatorComponent, ()> for Rectangle {}
```

The impl compiles only if [`CanUseComponent`](./can_use_component.md) holds. The types behind a
colon stand in place of `()`. With `#[check_providers]`, the trait asks for
[`IsProviderFor`](./is_provider_for.md), and the impls are for the providers:

```rust
trait CheckAreaProviders<__Component__, __Context__, __Params__: ?Sized>:
    IsProviderFor<__Component__, __Context__, __Params__>
{
}

impl CheckAreaProviders<AreaCalculatorComponent, Room, ()> for RectangleArea {}
impl CheckAreaProviders<AreaCalculatorComponent, Room, ()> for ScaledArea<RectangleArea> {}
```

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html):

```text
CheckComponents -> CheckTable*

CheckTable      -> TableAttr* Generics? ContextType WhereClause? `{` CheckEntries `}`

TableAttr       -> `#` `[` `check_trait` `(` IDENTIFIER `)` `]`
                 | `#` `[` `check_providers` `(` Type ( `,` Type )* `,`? `)` `]`

ContextType     -> Type

CheckEntries    -> ( CheckEntry ( `,` CheckEntry )* `,`? )?

CheckEntry      -> CheckKey ( `:` CheckValue )?

CheckKey        -> Type
                 | `[` ( Type ( `,` Type )* `,`? )? `]`

CheckValue      -> CheckParam
                 | `[` ( CheckParam ( `,` CheckParam )* `,`? )? `]`

CheckParam      -> Generics? Type
```

Each attribute can stand once on a table, in any order.

## Errors

**No type for a parameter.** If a provider serves only some types, `AreaCalculatorComponent` alone
fails, although the wiring is right. rustc hints at it with ``expected `Rectangle`, found `()` ``.
[`cargo cgp check`](/docs/tooling/cargo-cgp/check) says what to write:

```text
error[E0277]: [CGP-E060] the check of `AreaCalculatorComponent` on `App` names no parameters, so it checks the component at the unit parameters `()`
  = help: check it at the parameters its provider implements: `AreaCalculatorComponent: Rectangle`
```

**A misspelled type.** This is an open bug. In `check_components! { Ap { GreeterComponent } }`, the
error ``cannot find type `Ap` in this scope`` stands at `GreeterComponent`, and the compiler offers
to replace this key with `App`. Correct the name of the type, and leave the key.

**The same check twice** fails with `E0119`, also when a list has two types that overlap, as
`[Vec<u8>, <T> Vec<T>]`. The error marks the code from the name of the macro to the second check.
The compile-errors page lists [the other mistakes in a check](../errors.md#mistakes-in-a-check).

**An array** in `EncoderComponent: [u8; 4]` fails with ``expected `,` ``, since the brackets start a
list. Write `[[u8; 4]]`.

Source:
[`types/check_components/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/check_components)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
