---
title: '#[bounds] — promise a trait on a type'
description: 'Declare that a type of a CGP module always implements a trait such as Clone, so that code which imports the type can rely on it.'
sidebar_label: '#[bounds]'
sidebar_position: 4
slug: /reference/attributes/bounds
---

# `#[bounds]`

`#[bounds]` promises a trait on a type of a [`#[cgp_module]`](./cgp_module.md) of [Context-Generic
Programming (CGP)](/docs/). [Code outside the module](./cgp_module.md#the-types-outside-the-module)
that imports the type can then use the trait.

```rust
#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod wallets {
    use super::HasCurrencyType;

    #[bounds(Clone)]
    #[derive(Clone)]
    pub struct Wallet {
        pub currency: Currency,
        pub cents: u64,
    }

    pub fn new_wallet(currency: Currency, cents: u64) -> Wallet {
        Wallet { currency, cents }
    }
}

#[cgp_fn]
#[use_type(HasCurrencyType.Currency, Wallets.Wallet)]
pub fn twin_wallets(&self, currency: Currency, cents: u64) -> (Wallet, Wallet) {
    let wallet = Self::new_wallet(currency, cents);
    (wallet.clone(), wallet)
}
```

`twin_wallets` sees only the name `Wallet`, and not the struct with its derive. The promise lets it
call `clone`.

## Forms

The attribute stands on a `pub` struct, enum, or type alias of the module, and takes a list of
traits or lifetimes, as `#[bounds(Clone, PartialEq)]`.

- **The type has to implement the trait,** here through the derive. The attribute implements
  nothing.
- **The list has commas.** A `+` is rejected, and so is `?Sized`.
- **A bound can name other types of the module,** as `#[bounds(PartialEq<Quote>)]`, by their plain
  names.
- **A type with a parameter of its own** has to meet the promise for every argument. Put what the
  derive needs on the parameter, as `pub struct Tagged<T: Debug>` under `#[bounds(Debug)]`.

The promise binds the whole module. A context with a currency that has no `Clone` loses every
function of `wallets`. When only one function needs the trait, that function can ask for it, as
`where Wallet: Clone`, and the module serves all contexts.

Code that [imports the type with `open`](../abstract-types/use_type_open.md) sees the struct, and
needs the promise less often.

## Expansion

The associated type gets the bounds, as `type Wallet: Clone;`, and the impl gets the predicate
`Wallet<Self>: Clone`.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html), the argument
of the attribute is a list of Rust's [trait
bounds](https://doc.rust-lang.org/reference/trait-bounds.html):

```text
BoundsArgs -> ( TypeParamBound ( `,` TypeParamBound )* `,`? )?
```

Source:
[`cgp_module/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/cgp_module)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
