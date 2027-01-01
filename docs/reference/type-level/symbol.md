---
title: 'Symbol! — a name as a type'
description: 'Write the name of a field as a Rust type, as CGP needs it to find the field: where you write one yourself, and how it expands.'
sidebar_label: 'Symbol!'
sidebar_position: 1
slug: /reference/macros/symbol
---

# `Symbol!`

`Symbol!("name")` is a [name as a type](./index.md). [Context-Generic Programming (CGP)](/docs/)
uses it as the tag of a field or a variant.

```rust
use cgp::core::field::impls::UseField;
use cgp::prelude::*;

#[cgp_getter]
pub trait HasName {
    fn name(&self) -> &str;
}

#[derive(HasField)]
pub struct Person {
    pub first_name: String,
}

delegate_components! {
    Person {
        NameGetterComponent: UseField<Symbol!("first_name")>,
    }
}
```

`person.name()` reads the field `first_name`. Most code needs no `Symbol!`, because
[`#[implicit]`](../fields/implicit.md) arguments, getters, and derives take the name from an
argument, a method, or a field.

## Forms

The macro takes one string literal. Two symbols are the same type when their strings are equal:

- **Every string literal works,** as `Symbol!("")`, `Symbol!("世界")`, or `Symbol!(r"raw")`, which is
  the type of `Symbol!("raw")`.
- **Anything else is refused** with `expected string literal`. This includes `concat!(..)` and
  `stringify!(..)`, which Rust does not expand first. A `$name:literal` of `macro_rules!` works.
- **A suffix behind the literal** is ignored, as in `Symbol!("abc"foo)`.
- **For a field with a raw name,** such as `r#type`, write `Symbol!("type")`.
- **The field of a tuple struct** has the tag [`Index<0>`](./index_type.md), and not `Symbol!("0")`.

A symbol stands where a type is expected. To pass one to a function, write
[`PhantomData::<Symbol!("name")>`](./phantom_data.md). Its text comes from
[`StaticString`](./static_string.md), or from `Display`:

```rust
let name = <Symbol!("width")>::default();

assert_eq!(name.to_string(), "width");
```

A width in the format, as `{:>6}`, has no effect on a symbol. Format the `to_string()` instead.

## Expansion

The string becomes a list of its characters, with its length in front:

```rust
// Symbol!("abc")
Symbol<3, Chars<'a', Chars<'b', Chars<'c', Nil>>>>
```

Stable Rust does not take a `&str` as the parameter of a type, but it takes a `char`. The length
counts bytes, as `str::len` does, so `Symbol!("世界")` has the length 6 and two characters. The struct
behind the macro comes from `cgp::core::field::types`:

```rust
pub struct Symbol<const LEN: usize, Chars>(pub PhantomData<Chars>);
```

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html):

```text
SymbolInput -> STRING_LITERAL
```

## Errors

- **A misspelled name** is a type of its own, so the error says that a field is missing. [The group
  page](./index.md#example) shows how to read it.
- **A symbol in the place of a value,** as `let tag = Symbol!("name");`, gives three errors. The
  note of the first one names the cause:

  ```text
  = note: the usage of `Symbol!` is likely invalid in expression context
  ```

- **A letter with an accent** can be one character or two in Unicode. Rust unifies the name of a
  field, and the macro does not. Type `é` as one character, or the symbol misses the field.

Source:
[`symbol.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/macros/cgp-macro-core/src/types/field/symbol.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
