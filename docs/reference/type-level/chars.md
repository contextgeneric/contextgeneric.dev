---
title: 'Chars — a character of a name'
description: 'How to read a Chars list in a Rust error of CGP: the name of a field, spelled out one character at a time behind Symbol!.'
sidebar_label: 'Chars'
sidebar_position: 12
slug: /reference/types/chars
---

# `Chars`

`Chars<CHAR, Tail>` is one character of a [name as a type](./index.md), and the rest of it. It
stands behind [`Symbol!`](./symbol.md) in [Context-Generic Programming (CGP)](/docs/), and you meet
it in errors and expansions.

`Symbol!("hi")` is this type:

```rust
Symbol<2, Chars<'h', Chars<'i', Nil>>>
```

Read the characters in turn, and you have the name. rustc prints an `_` for a character that it
leaves out because another name has the same one there.

## Forms

```rust
pub struct Chars<const CHAR: char, Tail>(pub PhantomData<Tail>);
```

The type comes from `cgp::core::field::types`. `Tail` is the next `Chars`, or [`Nil`](./nil.md) at
the end. Write a name with `Symbol!`, and not with this type. A list without its `Symbol` lacks the
length that [`StaticString`](./static_string.md) needs.

Source:
[`chars.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-base-types/src/types/chars.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
