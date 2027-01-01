---
title: 'PathCons — the type behind a path'
description: 'How to read a PathCons list in a Rust error or an expansion of CGP: a path of a wiring table, with one segment in each cell.'
sidebar_label: 'PathCons'
sidebar_position: 9
slug: /reference/types/path_cons
---

# `PathCons`

`PathCons<Head, Tail>` is one segment of a [path](./path.md), and the rest of it. You meet it in
errors and expansions of [Context-Generic Programming (CGP)](/docs/) where the code has an `@` path
of a [namespace](./index.md).

`Path!(@app.GreeterComponent)` is this type:

```rust
PathCons<Symbol!("app"), PathCons<GreeterComponent, Nil>>
```

Read the first argument of each `PathCons` in turn, and you have the path. rustc spells a name such
as `app` out as well, as `Symbol<3, Chars<'a', Chars<'p', Chars<'p', Nil>>>>`.
[`Symbol!`](../type-level/symbol.md) explains this form.

## Forms

```rust
pub struct PathCons<Head: ?Sized, Tail: ?Sized>(pub PhantomData<Head>, pub PhantomData<Tail>);
```

The type comes from `cgp::core::base::types`. A segment needs no known size, so `str` can be one.
The end of the list has a meaning:

| The list ends in | It is |
| --- | --- |
| `Nil` | One complete path, such as the target of a route |
| `__Wildcard__` | The key of an entry in a table, which covers every longer path |

Write a path with `@` in a table, or with `Path!`, and not with this type.

Source:
[`path.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-base-types/src/types/path.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
