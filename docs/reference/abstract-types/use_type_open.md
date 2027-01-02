---
title: '#[use_type] with open — open a type'
description: 'Import a struct or an enum of a #[cgp_module] so that CGP code outside the module can build it, match it, and read its fields.'
sidebar_label: '#[use_type] with open'
sidebar_position: 3
slug: /reference/attributes/use_type_open
---

# `#[use_type]` with `open`

With `open`, [`#[use_type]`](./use_type.md) of [Context-Generic Programming (CGP)](/docs/) imports a
type of a [module](../functions/cgp_module.md) together with its fields. A plain import can only
pass such a type on.

The module `transfers` has a struct with an [abstract type](./index.md) in it:

```rust
use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod transfers {
    use super::HasCurrencyType;

    pub struct Amount {
        pub currency: Currency,
        pub cents: u64,
    }

    pub enum Outcome {
        Held { amount: Amount },
        Done(Amount),
    }

    pub struct Pair(pub Amount, pub Amount);
}
```

A function outside the module opens `Amount`, and builds one:

```rust
#[cgp_fn]
#[use_type(HasCurrencyType.Currency, Transfers.{open Amount})]
pub fn one_cent(&self, currency: Currency) -> Amount {
    Amount { currency, cents: 1 }
}
```

## Forms

`open` stands in front of the name, in braces:

| Argument | What it opens |
| --- | --- |
| `Transfers.{open Amount, open Outcome}` | Two types of a module |
| `Transfers.{open Amount as Money}` | `Amount`, under the name `Money` |
| `Transfers.{open Amount} in Bank` | The `Amount` of the context `Bank` |
| `Tags<u8>.{open Tag}` | A type of a module with [`#[generics]`](../functions/generics.md) |
| `Tags<u8>.{open Tagged<V>}` | A type with a parameter of its own |

The attribute works beside [`#[cgp_fn]`](../functions/cgp_fn.md),
[`#[cgp_impl]`](../components/cgp_impl.md), `#[cgp_module]`, and
[`#[cgp_builder]`](../extensible-data/builder-functions/cgp_builder.md). Some rules limit it:

- **Import the type beside the trait,** as `use crate::{Amount, Transfers};`. Without it, the
  attribute fails with `E0425`, ``cannot find type `Amount` ``. A path to the trait, as
  `ledger::Transfers.{open Amount}`, finds both.
- **A type with a parameter of its own needs its argument,** as `Tagged<V>`. The argument is a type,
  a parameter of the function, or another import. If the module has a default, as
  `#[generics(T = u8)]`, write `Tags<u8>` nevertheless for such a type. For `Tag`, the plain `Tags`
  is enough.
- **A module with a lifetime** takes it in the path, as `Tags<'a, u8>.{open Tag}`. The lifetime is
  `'static` or one of the function. If the type borrows an abstract type, repeat the bound of the
  module, as `#[uses(HasCurrencyType<Currency: 'a>)]`. Without it, the function
  fails with `E0309`.
- **No `=`,** since `open` fixes the type already.
- **Not for a type without an abstract type in it.** The attribute fails with `E0107`, `struct takes
  0 generic arguments`. Import the struct with `use` instead.

## Expansion

The impl gets a bound that says which struct stands behind the type, and the macro adds the context
to each literal and pattern. This function uses all three types:

```rust
#[cgp_fn]
#[use_type(Transfers.{open Amount, open Outcome, open Pair})]
pub fn settle(&self, outcome: Outcome, pair: Pair) -> (Amount, Pair) {
    let Pair(first, second) = pair;

    match outcome {
        Outcome::Held { amount: Amount { currency, cents } } => {
            (Amount { currency, cents }, Pair(second, first))
        }
        Outcome::Done(amount) => (amount, Pair(first, second)),
    }
}
```

It becomes:

```rust
pub trait Settle: Transfers {
    fn settle(
        &self,
        outcome: <Self as Transfers>::Outcome,
        pair: <Self as Transfers>::Pair,
    ) -> (<Self as Transfers>::Amount, <Self as Transfers>::Pair);
}

impl<__Context__> Settle for __Context__
where
    Self: Transfers<Amount = Amount<Self>, Outcome = Outcome<Self>, Pair = Pair<Self>>,
{
    fn settle(
        &self,
        outcome: <Self as Transfers>::Outcome,
        pair: <Self as Transfers>::Pair,
    ) -> (<Self as Transfers>::Amount, <Self as Transfers>::Pair) {
        let Pair::<Self> { 0: first, 1: second } = pair;

        match outcome {
            Outcome::<Self>::Held { amount: Amount::<Self> { currency, cents } } => {
                (Amount::<Self> { currency, cents }, Pair::<Self> { 0: second, 1: first })
            }
            Outcome::<Self>::Done(amount) => (amount, Pair::<Self> { 0: first, 1: second }),
        }
    }
}
```

`Amount<Self>` is the alias that the module writes for its struct. It takes the context first, and
then the arguments of the module and of the type, as `Tagged<Self, u8, V>`. A lifetime of the module
stands in front, as `Tag<'a, Self, u8>`.

## Errors

**A literal without `open`.** With a plain `Transfers.Amount`, a literal fails, and
[`cargo cgp check`](/docs/tooling/cargo-cgp/check) says what to write:

```text
error[E0308]: [CGP-E073] the module type `Amount` of `Transfers` is not open here
   = help: open it in the definition's `#[use_type]`, as `#[use_type(Transfers.{open Amount})]`
```

Other uses of such a type have [errors of their own](../errors.md#a-type-of-a-cgp-module).

**The call of another macro.** The name is not replaced there, so
`matches!(outcome, Outcome::Done(_))` fails with `E0284`. Write the context yourself, as
`Outcome::<Self>::Done(_)`, and for a tuple struct `Pair::<Self> { 0: first, 1: second }`.

**A tuple pattern that skips its first fields,** as `Pair(.., second)`, fails with `E0532`, because
the macro cannot count the fields. Write `Pair(_, second)`.

**An attribute on an argument,** as `Pair(first, #[allow(unused)] second)`, fails with `E0658`. Put
it on the statement around the call.

Source:
[`use_type/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/attributes/use_type)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
