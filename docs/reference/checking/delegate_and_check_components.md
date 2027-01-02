---
title: 'delegate_and_check_components!'
description: 'Write a CGP wiring table and check its entries in one call: types for parameters, skipped entries, and the forms that it wires without a check.'
sidebar_label: 'delegate_and_check_components!'
sidebar_position: 2
slug: /reference/macros/delegate_and_check_components
---

# `delegate_and_check_components!`

`delegate_and_check_components!` writes a table as
[`delegate_components!`](../wiring/delegate_components.md) does, and [checks](./index.md) each plain
entry of it, in [Context-Generic Programming (CGP)](/docs/).

```rust
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) -> String {
        format!("Hello, {name}!")
    }
}

#[derive(HasField)]
pub struct Person {
    pub name: String,
}

delegate_and_check_components! {
    Person {
        GreeterComponent: GreetHello,
    }
}
```

Without the field `name`, the entry would fail, and the error would name the field.

Do not use this macro for a [table that several types
share](../wiring/index.md#a-table-that-several-types-share). It would look for the fields in the
table, and not in the types that use it.

## Forms

The macro takes one table in the form of `delegate_components!`. It has no `where` clause.

### What it checks

| Entry | Checked |
| --- | --- |
| `GreeterComponent: GreetHello`, also with a list of keys | Yes |
| `GreeterComponent -> PersonComponents` | Yes |
| `type Width = u32;` | Yes, with the bounds of the abstract type |
| An entry with a path, as `@AreaCalculatorComponent.Circle: CircleArea` | No |
| `GreeterComponent => @path` | No |
| `open`, `namespace`, and `for`, and a `type` statement with a path | No |

The macro wires the last three rows without a message. If a table has one of them, use
`delegate_components!`, and list the components in a [`check_components!`](./check_components.md).

### Types for a parameter: `#[check_params]`

For a trait with type parameters, `#[check_params(..)]` names the types to check. Each one is a
check of its own, and several parameters of one trait stand in parentheses:

```rust
delegate_and_check_components! {
    App {
        #[check_params(Rectangle, Circle)]
        AreaCalculatorComponent: ShapeArea,

        #[check_params((Rectangle, f64))]
        ScalerComponent: ScaleShape,
    }
}
```

Without the attribute, the macro checks the type `()`. Such a check passes for a provider that takes
every type, and shows nothing. For a provider of `Rectangle`, it fails.

### No check: `#[skip_check]`

`#[skip_check]` wires an entry without a check. This suits a provider that wraps another, which you
check [one by one](./check_components.md#checking-each-provider-instead-of-the-context):

```rust
delegate_and_check_components! {
    Room {
        PerimeterCalculatorComponent: RectanglePerimeter,

        #[skip_check]
        AreaCalculatorComponent: ScaledArea<RectangleArea>,
    }
}

check_components! {
    #[check_providers(RectangleArea, ScaledArea<RectangleArea>)]
    Room {
        AreaCalculatorComponent,
    }
}
```

An empty `#[check_params()]` also skips the check, and gives no message.

### Where the attributes stand

Both attributes stand in front of an entry or a `type` statement, and an entry takes one of them. In
a list, they can stand in front of the list and of a key inside it. The types of both places are
then joined:

```rust
delegate_and_check_components! {
    App {
        #[check_params(Rectangle)]
        [
            #[check_params(Circle)]
            AreaCalculatorComponent,
            PerimeterCalculatorComponent,
        ]: AnyShape,
    }
}
```

Here, `AreaCalculatorComponent` is checked for both shapes, and `PerimeterCalculatorComponent` for
`Rectangle`.

An attribute in front of an entry that gets no check is refused. Inside a [nested
table](../wiring/delegate_components.md#nested-tables), an attribute compiles and has no effect.

### The name of the check

The generated trait is called `__CanUse` with the name of the type, as `__CanUsePerson`. This
differs from the name in `check_components!`, so both macros can stand in one module.
`#[check_trait(Name)]` in front of the type sets another name. A type that is not a plain name needs
it, as `&'a Person`.

### Keys with a parameter

Some components have [the parameter of the trait in their
key](../components/cgp_component.md#names). Repeat the parameter for such a key, as
`#[check_params(Shape)] <Shape> AreaComponent<Shape>: AnyShape`. Without the attribute, the check is
for `()`, and fails.

## Expansion

The macro writes the impls of
[`delegate_components!`](../wiring/delegate_components.md#under-the-hood), and then the trait and
the impls of a [check](./check_components.md#expansion):

```rust
trait __CanUsePerson<__Component__, __Params__: ?Sized>:
    CanUseComponent<__Component__, __Params__>
{
}

impl __CanUsePerson<GreeterComponent, ()> for Person {}
```

## Formal grammar

The body is that of [`delegate_components!`](../wiring/delegate_components.md#formal-grammar), which
defines `Statement`, `TypeStmt`, and `Mapping`. In the Rust Reference's
[notation](https://doc.rust-lang.org/reference/notation.html), the attributes stand here:

```text
DelegateAndCheck -> TableAttr? Generics? `new`? TargetType `{` TableBody `}`

TableAttr        -> `#` `[` `check_trait` `(` IDENTIFIER `)` `]`

TableBody        -> CheckedStatement* ( CheckedMapping ( `,` CheckedMapping )* `,`? )?

CheckedStatement -> EntryAttr? TypeStmt
                  | Statement

CheckedMapping   -> EntryAttr? Mapping

EntryAttr        -> `#` `[` `check_params` `(` ( Type ( `,` Type )* `,`? )? `)` `]`
                  | `#` `[` `skip_check` `]`
```

## Errors

**Two parameters without parentheses.** `#[check_params(Rectangle, f64)]` asks for two checks, one
for `Rectangle` and one for `f64`. For a trait with two parameters, both fail with `E0277`. Write
`#[check_params((Rectangle, f64))]`.

**One type in front of a list and inside it** is checked twice, which fails with `E0119`.
`#[skip_check]` at one place and `#[check_params]` at the other fails with
`cannot combine #[skip_check] with #[check_params]`.

Source:
[`types/delegate_and_check_components/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/delegate_and_check_components)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
