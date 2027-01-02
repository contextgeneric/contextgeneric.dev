---
title: '#[cgp_module] — functions with their types'
description: 'Turn a module into one CGP trait, whose structs can have fields of types that the context chooses: items, attributes, type names, and expansion.'
sidebar_label: '#[cgp_module]'
sidebar_position: 2
slug: /reference/macros/cgp_module
---

# `#[cgp_module]`

`#[cgp_module]` turns a module into one trait. In [Context-Generic Programming (CGP)](/docs/), it
serves [functions that share a struct](./index.md#functions-that-share-a-struct) whose fields have
types that the context chooses.

```rust
use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_type]
pub trait HasQuantityType {
    type Quantity: PartialOrd;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency, HasQuantityType.Quantity)]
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
}
```

An application chooses the two types, and has the field `max_quantity`. The functions are then its
methods:

```rust
#[derive(HasField)]
pub struct App {
    pub max_quantity: u64,
}

delegate_components! {
    App {
        type currency_type_provider::Currency = String;
        type quantity_type_provider::Quantity = u64;
    }
}

pub fn main() {
    let app = App { max_quantity: 10 };
    let amount = App::new_amount("EUR".to_owned(), 5);

    assert!(app.within_limit(&amount));
}
```

## Forms

The attribute stands on a module with a body. The trait has the name of the module in PascalCase,
here `Transfers`. `#[cgp_module(CanTransfer)]` names it otherwise, by the same rules as for
[`#[cgp_fn]`](./cgp_fn.md#forms).

### Items of the module

| Item | With `pub` | Without |
| --- | --- | --- |
| A function with `self` | A method of the trait | A method for the module alone |
| A function without `self` | A function called on the type, as `App::new_amount(..)` | The same, for the module alone |
| A struct, an enum, or a type alias | A type of the trait | A type for the module alone |
| A `use` | Also reaches the parent module | Stays in the module |

- **Calls inside the module** go through `self` or `Self`, as `Self::new_amount(..)`. A plain
  `new_amount(..)` fails with `E0425`. An `async fn` that calls itself needs a `Box::pin` around the
  call.
- **Ordinary attributes** stay on their item, such as `#[derive(..)]`, `#[inline]`, and doc
  comments.
- **Attributes of CGP on an item** are [`#[implicit]`](../fields/implicit.md) on an argument,
  [`#[bounds]`](./bounds.md) on a `pub` type, and
  [`#[builder]`](../extensible-data/builder-functions/builder.md) on a `pub` function.

The module cannot hold other items, such as a constant, a trait, or an impl. It also rejects
`pub(crate)`, and a lifetime parameter on a `pub` type. An implicit argument cannot have a type that
names a parameter of its function. Declare that parameter in [`#[generics]`](./generics.md). Names
must not clash, such as a type with the name of the trait or of an imported type. The message names
the item to change.

### Attributes of the module

The module takes [`#[use_type]`](../abstract-types/use_type.md),
[`#[uses]`](../dependencies/uses.md), [`#[extend]`](../dependencies/extend.md),
[`#[extend_where]`](../dependencies/extend_where.md),
[`#[impl_generics]`](../dependencies/impl_generics.md),
[`#[use_provider]`](../dependencies/use_provider.md),
[`#[handle_error]`](../error-handling/handle_error.md), and
[`#[handle_log]`](../logging/handle_log.md). [`#[generics]`](./generics.md) gives it parameters.
Each one stands on the module and holds for all its functions.

- **The functions share their needs.** A context needs every field and trait that any function of
  the module needs, even to call another one. Divide a module whose functions need different things.
- **The body imports the traits that the attributes name,** as `use super::HasCurrencyType;`.
  Without the import, the error is `cannot find trait`, `E0405`, on the attribute.

### Names in the parent module

The macro makes the module private, and exports its public items to the parent. `Transfers` and
`Amount` are therefore names of the parent:

- **A trait that hides one of Rust,** as `mod send` gives `Send`, needs [a name of your
  own](./index.md#rules-for-the-group). In the same way, `pub type Result<T>` in the module also
  changes what `Result` means in the parent.
- **Two modules with a type of the same name** can stand side by side. Code in the parent that uses
  the name fails with `E0659`. Choose one with `pub use transfers::Amount;`.

### The types outside the module

`Amount<App>` is the amount of one application. Code that knows the application uses this name:

```rust
#[derive(HasField)]
pub struct Account {
    pub balance: Amount<App>,
}
```

A literal names the application as well, as `Amount::<App> { currency, quantity }`.

Generic code imports the type with [`#[use_type]`](../abstract-types/use_type.md), in one of two
ways. A plain import can pass the value on, and cannot read its fields. [An import
with `open`](../abstract-types/use_type_open.md) can also build the struct and read its fields:

```rust
#[cgp_fn]
#[use_type(Transfers.Amount)]
pub fn count_allowed(&self, amounts: Vec<Amount>) -> usize {
    amounts.iter().filter(|amount| self.within_limit(amount)).count()
}

#[cgp_fn]
#[use_type(HasQuantityType.Quantity, Transfers.{open Amount})]
pub fn into_quantity(&self, amount: Amount) -> Quantity {
    amount.quantity
}
```

Prefer the plain import. The module can then change the fields of `Amount`, and only code with
`open` has to follow. A type with a parameter of its own gets its argument in the import with
`open`, as `Tags.{open Tagged<u8>}`.

### An impl for a type of the module

The macro keeps the struct in an inner module, whose name ends in `_types`. An impl stands beside
the module, and names the struct there with one parameter for each abstract type that it uses. This
one is for a struct `Price` of a module `prices`:

```rust
impl<Currency: Display> Display for prices_types::Price<Currency> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} cents {}", self.cents, self.currency)
    }
}
```

A derive stands on the struct and asks the same parameters. `#[derive(Debug)]` therefore works for
each application whose types have `Debug`, and does not ask `App` for it.

With several parameters, their order is as follows. Each item has only the groups that it uses:

- **The struct in the inner module:** the lifetimes of `#[generics]`, its own lifetimes, the context
  if the type mentions `Self`, the abstract types in the order of their imports, the other
  parameters of `#[generics]`, and its own.
- **The name in the parent:** the same lifetimes, the context, the other parameters of
  `#[generics]`, and its own.

### A type name inside a macro

In signatures, bodies, patterns, and attributes of the module, the plain name `Amount` is enough.
The macro cannot see names inside another macro's call or a `use`. Write them as follows, for an
enum `Outcome`, a tuple struct `Fee`, and an alias `Items`:

| Place | Write |
| --- | --- |
| A variant in `matches!`, `vec!`, or `raise_error!` | `Outcome::<Self>::Held(_)` |
| A tuple struct in such a call | `outcomes_types::Fee(currency)` |
| A type in such a call | `Vec::<Outcome<Self>>::new()` |
| A `use` of the variants | `use outcomes_types::Outcome::*;` |
| An alias in an expression, in any place | `Items::<Self>::new()` |

## Expansion

Take a module with one type and one function:

```rust
#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod prices {
    use super::HasCurrencyType;

    pub struct Price {
        pub currency: Currency,
        pub cents: u64,
    }

    pub fn free(currency: Currency) -> Price {
        Price { currency, cents: 0 }
    }
}
```

The macro gives the struct a parameter, and adds an alias that takes the context:

```rust
mod prices {
    use super::HasCurrencyType;

    #[doc(hidden)]
    pub mod prices_types {
        use super::*;

        pub struct Price<Currency> {
            pub currency: Currency,
            pub cents: u64,
        }
    }

    pub type Price<Context> = prices_types::Price<<Context as HasCurrencyType>::Currency>;

    pub trait Prices: HasCurrencyType {
        type Price;

        fn free(currency: <Self as HasCurrencyType>::Currency) -> Self::Price;
    }

    impl<__Context__> Prices for __Context__
    where
        Self: HasCurrencyType,
    {
        type Price = Price<Self>;

        fn free(currency: <Self as HasCurrencyType>::Currency) -> Self::Price {
            prices_types::Price { currency, cents: 0 }
        }
    }
}

pub use prices::*;
```

Functions without `pub` go to a second trait, `__PricesPrivate`. A type that mentions neither an
abstract type nor `Self` stays as it is, unless the module has `#[generics]`.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html), the argument
of the attribute is:

```text
CgpModuleArgs -> IDENTIFIER?
```

## Errors

**A type name without its context.** `E0284`, ``cannot infer type for type parameter `Context` ``,
has two usual causes. One is a name [inside a macro](#a-type-name-inside-a-macro). The other is a
literal outside the module, such as `Amount { .. }` for `Amount::<App> { .. }`. The compile-errors
page shows [this message, and those of a type that is not
open](../errors.md#a-type-of-a-cgp-module).

**Too many arguments.** `Amount<Self>` in an attribute of the module fails with `E0107`, and so does
a path such as `self::Amount`. Write the plain name there. In a module whose struct has a parameter
of its own, a turbofish as in `Tagged::<u8> { .. }` fails with the same code. Put the type into the
`let` in its place, as `let tagged: Tagged<u8> = Tagged { .. };`.

**An abstract type behind a path.** In a struct of the module, write `Currency`. `Self::Currency`
fails with `E0223` there, and the full path with `E0277`.

**A context that names itself.** A field `balance: <App as Transfers>::Amount` in `App` fails with
`E0275`, an overflow. Write `Amount<App>`.

**An unused parameter.** In a module with [`#[generics]`](./generics.md#types-of-the-module), a
struct that leaves a parameter unused fails with `E0392` or `E0091`. Add a `PhantomData` field. A
`#[cfg]` that removes the only field with an abstract type has the same effect.

**``the size for values of type `Self` cannot be known``.** This `E0277` comes from a function whose
signature names a private type with `Self` in it. Add `where Self: Sized` to the function, or
`#[extend(Sized)]` to the module.

**A path in a field of a struct.** The struct stands one module deeper than it is written. A field
`rate: super::Rate` therefore needs `use super::Rate;` in the module and then `Rate`, or a path from
`crate::`. The same holds for a derive, such as `#[derive(super::MyDerive)]`. A derive that replaces
one of Rust, such as `derive_more::Debug`, needs its full path, or it is ambiguous (`E0659`).

**A name with two meanings.** `#[extend(HasAmount)]` fails with `E0221` when that trait also has a
type `Amount`. A module named `prices_types` beside `prices` fails with `E0659`. Rename one of the
two.

**A name inside a nested item.** A `fn` or a `struct` inside a function cannot use the types of the
module, and fails with `E0107` or `E0423`. Write a function without `pub` in the module instead.

**An alias with a wrong number of arguments.** In another type of the module, a surplus argument of
an alias is dropped without an error. Write exactly the arguments that the alias declares.

**A switch with `#[cfg]`.** The bounds of a function stay when a `#[cfg]` removes it. A type with
`#[bounds]` that is removed breaks the module, with `E0425`. Write two modules of the same name,
each under its `#[cfg]`.

These are open bugs:

- **An unsized abstract type** cannot stand in a struct of the module. Give the struct a parameter
  of its own, as `pub struct Page<Body: ?Sized> { pub text: Box<Body> }`.
- **`#[deprecated]` on a function** fails, and `#[must_use]` gives a warning.
- **rustdoc** shows neither the comment of the module nor the fields of its structs. Describe both
  in the comment of the struct.

Source:
[`cgp_module/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/cgp_module)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
