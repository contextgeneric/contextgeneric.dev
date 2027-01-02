---
title: '#[generics] — parameters of a CGP module'
description: 'Give all functions and types of a CGP module a common type, lifetime, or const parameter, and hold what a type leaves unused.'
sidebar_label: '#[generics]'
sidebar_position: 3
slug: /reference/attributes/generics
---

# `#[generics]`

`#[generics]` gives a [`#[cgp_module]`](./cgp_module.md) of [Context-Generic Programming
(CGP)](/docs/) parameters that all its [functions and types](./index.md) share.

Use it for a type that the functions have to agree on, and that is not chosen by the context. In
this module, the tag of a payment can have any type:

```rust
#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
#[generics(Tag: PartialEq)]
pub mod payments {
    use super::HasCurrencyType;

    pub struct Payment {
        pub currency: Currency,
        pub tag: Tag,
    }

    pub fn payment(currency: Currency, tag: Tag) -> Payment {
        Payment { currency, tag }
    }

    pub fn same_tag(first: &Payment, second: &Payment) -> bool {
        first.tag == second.tag
    }
}

pub fn main() {
    let first: Payment<App, u8> = App::payment("EUR".to_owned(), 1);
    let second = App::payment("USD".to_owned(), 1);

    assert!(App::same_tag(&first, &second));
}
```

`App` has the trait `Payments<Tag>` for every `Tag` that can be compared.

## Forms

The attribute takes lifetimes, types, and consts, with their bounds and defaults, as
`#[generics('a, Label, const DIGITS: usize = 3)]`. Write each bound at its parameter, because a
`where` clause is rejected. Several attributes add their parameters in order.

- **Inside the module,** the parameters have their plain names, and so do the types of the module.
- **Outside,** the arguments follow the context, as `Payment<App, u8>`. Lifetimes stand in front of
  it, as `Code<'a, App, u8, 3>`.
- **A call** that leaves the arguments open names the trait, as
  `<App as Payments<u8>>::payment("EUR".to_owned(), 1)`.
- **An import** gives the arguments to the trait, as `#[use_type(Payments<u8>.Payment)]`.

### Types of the module

Every type of such a module takes the context and every parameter, also one that it does not use.
Rust rejects an unused parameter, so the type holds it in a `PhantomData`:

```rust
#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
#[generics('a, Label, const DIGITS: usize = 3)]
#[uses(HasCurrencyType<Currency: 'a>)]
pub mod codes {
    use core::marker::PhantomData;

    use super::HasCurrencyType;

    pub struct Code {
        pub currency: &'a Currency,
        pub digits: [u8; DIGITS],
        pub unused: PhantomData<(Self, Label)>,
    }

    pub fn new_code(currency: &'a Currency, digits: [u8; DIGITS]) -> Code {
        Code { currency, digits, unused: PhantomData }
    }
}
```

| Unused | Write |
| --- | --- |
| A type `Label` | `PhantomData<Label>` |
| The context, in a type without `Self` and without an abstract type | `PhantomData<Self>` |
| A lifetime `'a` | `PhantomData<&'a ()>` |
| A const | Nothing |

A type that should not have the parameters goes into a module without them. A derive on a struct
with a `PhantomData<Self>` asks the context for the trait too.

### Borrowed abstract types

`Code` borrows a `Currency` for `'a`, so Rust has to know that the currency lives that long. The
line `#[uses(HasCurrencyType<Currency: 'a>)]` says so, and keeps the bound on the impl. With
`#[extend_where(Currency: 'a)]`, the bound is part of the trait, and every user of the trait repeats
it.

## Expansion

The parameters go to the trait with their bounds and defaults, and to the impl without the defaults,
as `impl<'a, __Context__, Label, const DIGITS: usize> Codes<'a, Label, DIGITS> for __Context__`.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html), the argument
of the attribute is a list of Rust's [generic
parameters](https://doc.rust-lang.org/reference/items/generics.html):

```text
GenericsArgs -> ( GenericParam ( `,` GenericParam )* `,`? )?
```

## Errors

**An unused parameter.** The error is `E0392`, ``type parameter `Label` is never used``, on the
attribute and not on the struct. For the context, it is `E0091`. Add the `PhantomData` of the table.

**A missing bound on a lifetime.** Without the line with `#[uses]`, `Code` fails with `E0309`,
``the associated type `<__Context__ as HasCurrencyType>::Currency` may not live long enough``. The
compiler proposes a `where` clause behind `#[cgp_module]`, which is not valid there.

Source:
[`cgp_module/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/cgp_module)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
