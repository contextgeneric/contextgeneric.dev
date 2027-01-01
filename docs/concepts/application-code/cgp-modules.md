---
title: 'Share structs between generic functions'
sidebar_label: 'CGP modules'
sidebar_position: 3
slug: /concepts/cgp-modules
description: 'How a group of Rust functions can share a struct whose field types each application picks, without type parameters that spread through every signature.'
---

# CGP modules

An amount of money has a currency and a quantity. One application stores the quantity as a `u64`,
and another needs a decimal type. In [Context-Generic Programming (CGP)](/docs/), functions can
leave both types to the application, as [abstract types](../core-ideas/abstract-types.md). The
struct then needs a type parameter for each:

```rust
use core::fmt::Display;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency: Display;
}

#[cgp_type]
pub trait HasQuantityType {
    type Quantity: PartialOrd + Display;
}

pub struct Amount<Currency, Quantity> {
    pub currency: Currency,
    pub quantity: Quantity,
}

#[cgp_fn]
#[use_type(HasCurrencyType.Currency, HasQuantityType.Quantity)]
pub fn new_amount(currency: Currency, quantity: Quantity) -> Amount<Currency, Quantity> {
    Amount { currency, quantity }
}

#[cgp_fn]
#[use_type(HasCurrencyType.Currency, HasQuantityType.Quantity)]
pub fn within_limit(
    &self,
    #[implicit] max_quantity: &Quantity,
    amount: &Amount<Currency, Quantity>,
) -> bool {
    amount.quantity <= *max_quantity
}
```

This works, but the two parameters appear wherever an amount does. Each function imports both types,
even one that only passes an amount on. A third type in `Amount`, such as an exchange rate, changes
every signature. A struct that holds an `Amount` needs the parameters too.

## One import for all functions

A CGP module is an ordinary Rust module with the attribute
[`#[cgp_module]`](/docs/reference/macros/cgp_module). It imports the types once, and the struct and
the functions in it use them by name:

```rust
#[cgp_module]
#[use_type(HasCurrencyType.Currency, HasQuantityType.Quantity)]
#[handle_error]
pub mod transfers {
    use super::{HasCurrencyType, HasQuantityType};

    #[derive(Debug, PartialEq)]
    pub struct Amount {
        pub currency: Currency,
        pub quantity: Quantity,
    }

    pub fn new_amount(currency: Currency, quantity: Quantity) -> Amount {
        Amount { currency, quantity }
    }

    pub fn within_limit(&self, #[implicit] max_quantity: &Quantity, amount: &Amount) -> bool {
        amount.quantity <= *max_quantity
    }

    pub fn check_amount(&self, amount: Amount) -> Result<Amount, Error> {
        if !self.within_limit(&amount) {
            return Err(raise_error!("{} {} is above the limit", amount.quantity, amount.currency));
        }

        Ok(amount)
    }
}
```

The attributes on the module hold for everything in it. `#[handle_error]` is written once, and any
function of the module can then raise an error.

An application chooses the types in its [wiring](/docs/reference/glossary#wiring), and has the field
that `within_limit` reads:

```rust
use cgp_error_anyhow::UseAnyhowError;

#[derive(HasField)]
pub struct App {
    pub max_quantity: u64,
}

delegate_components! {
    App {
        namespace DefaultNamespace;
        type currency_type_provider::Currency = String;
        type quantity_type_provider::Quantity = u64;

        @cgp.core.error: UseAnyhowError,
    }
}

pub fn check_transfer(app: &App, quantity: u64) -> Result<Amount<App>, anyhow::Error> {
    app.check_amount(App::new_amount("EUR".to_owned(), quantity))
}
```

With a `max_quantity` of 10, `check_transfer(&app, 11)` fails with `11 EUR is above the limit`.

## What the module becomes

The macro turns `transfers` into one trait, `Transfers`. Each public function is a method of it, and
`Amount` is an associated type. The trait has a single implementation, for every
[context](/docs/reference/glossary#context) that has what the functions need. `App` has it, so the
functions are methods of `App`, and nothing names the module in the wiring.

The struct with the two type parameters still exists. The macro writes it into a module of its own,
and gives you an alias that takes the context in place of the parameters. `Amount<App>` is the
amount with the types that `App` chose. Code that belongs to one application uses this name, such as
a struct that stores an amount:

```rust
pub struct Account {
    pub balance: Amount<App>,
}
```

The parameters of the hidden struct are the abstract types, and not the context. This matters for
derives. `#[derive(Debug)]` on `Amount` needs `Debug` for the currency and the quantity, and does
not need it for `App`.

## The struct in other generic code

A function outside the module imports `Amount` in the same way as any abstract type. A plain import
says only that the type exists. The function can hold an amount and pass it on, and has no access to
the fields:

```rust
#[cgp_fn]
#[use_type(HasErrorType.Error, Transfers.Amount)]
pub fn check_all(&self, amounts: Vec<Amount>) -> Result<Vec<Amount>, Error> {
    amounts.into_iter().map(|amount| self.check_amount(amount)).collect()
}
```

Some functions have to build an amount or read its fields. An [open
import](/docs/reference/attributes/use_type_open) also says which struct the type is:

```rust
#[cgp_fn]
#[use_type(Transfers.{open Amount})]
pub fn describe(&self, amount: &Amount) -> String {
    let Amount { currency, quantity } = amount;

    format!("{quantity} {currency}")
}
```

The word `open` therefore marks the code that depends on the fields. When the module changes the
fields of `Amount`, `describe` may need a change, and `check_all` does not. Use the plain import
wherever it is enough.

## The limits of a module

- **Every application runs the same functions.** An operation that applications should be able to
  replace belongs in a [component](../core-ideas/consumer-and-provider-traits.md). A module can call
  the component through `#[uses]`.
- **The functions share their needs.** `App` needs the field `max_quantity` even to call
  `new_amount`, because all methods belong to one trait. Split a module when its functions need very
  different things.
- **A missing field shows at the first call.** A module is not a component, so
  [`check_components!`](../core-ideas/check-traits.md) cannot check it. A test can ask for the trait
  itself, with `fn check<Context: Transfers>() {}` and the call `check::<App>()`.

A single function does not need a module, even when it uses abstract types. A struct without
abstract types gains little from one, since it has no parameters to hide.

## Where to go next

- [Functions and modules](/docs/reference/functions) in the reference says when to use a function, a
  module, or a component, and has a page for each construct.
- [Abstract types](../core-ideas/abstract-types.md) explains how an application chooses the types
  that the module imports.
- [Application builders](./application-builders.md) puts functions to another use: each one sets a
  field of the application.
- *In practice:* [`payment-import`](/docs/projects/cgp-examples/payment-import) has its whole import
  in one module, which two applications use with different types.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
