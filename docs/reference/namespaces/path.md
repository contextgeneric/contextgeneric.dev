---
title: 'Path! — a path in a wiring table'
description: 'How CGP reads the @app.GreeterComponent paths of its wiring tables: which segments are names, which are types, and how to write one as a type.'
sidebar_label: 'Path!'
sidebar_position: 8
slug: /reference/macros/path
---

# `Path!`

`Path!` writes a path as a type. In [Context-Generic Programming (CGP)](/docs/), a path is a key of
a wiring table, under which a [namespace](./index.md) looks a component up.

```rust
use cgp::core::error::ErrorRaiserComponent;
use cgp::prelude::*;

pub type ErrorRoute = Path!(@cgp.core.error.raiser.ErrorRaiserComponent);
```

You seldom need the macro. Tables, [`cgp_namespace!`](./cgp_namespace.md),
[`#[prefix]`](./prefix.md), and [`#[default_impl]`](./default_impl.md) take a path without it, with
the same rules for a segment.

## Forms

A path is an `@`, and one or more segments with dots between them. The spelling of a segment decides
whether it is a name or a type:

| Segment | Read as |
| --- | --- |
| `app`, `my_type`, `string` | The name, as `Symbol!("app")` |
| `ErrorRaiserComponent` | The type |
| `u32`, `bool`, `char`, `str`, and the other primitive types | The type |
| `Vec<u8>`, `&'static str`, `self::my_type` | The type |
| `r#type`, `r#Foo` | The name without the `r#`, as `Symbol!("type")` |

A word that begins with a lowercase letter from `a` to `z` is a name, unless it is a primitive type.
For a name that is a Rust keyword, or that begins with another character, write `r#` in front.

[`delegate_components!`](../wiring/delegate_components.md#the-key-forms) and `cgp_namespace!` also
take brackets and parameters in a key, as `@app.[FooComponent, BarComponent]`. `Path!` and the
attributes do not.

## Expansion

The segments become a list of [`PathCons`](./path_cons.md), which ends in `Nil`:

```rust
PathCons<
    Symbol!("cgp"),
    PathCons<
        Symbol!("core"),
        PathCons<
            Symbol!("error"),
            PathCons<Symbol!("raiser"), PathCons<ErrorRaiserComponent, Nil>>,
        >,
    >,
>
```

The key of an entry in a table ends in a parameter in place of `Nil`, and so covers every longer
path. `cargo cgp expand` prints such a key as a `PathCons` list, and other paths as `Path!(@..)`.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html):

```text
PathInput   -> `@` PathSegment ( `.` PathSegment )*

PathSegment -> Type
```

## Errors

- **A segment of the wrong kind compiles.** `@App` is a type and `@app` a name, and `@app.my_type`
  is a name even if you have a type `my_type`. The path then names an entry that nobody wrote, and a
  [check](../checking/check_components.md) reports it as missing. Write a type in lowercase through
  its module, as `self::my_type`.
- **A name that begins with `_` or a letter such as `é`** is read as a type, and fails with `E0425`.
  Write `r#_app`.

Source:
[`types/path/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/path)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
