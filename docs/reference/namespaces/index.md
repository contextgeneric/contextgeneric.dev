---
title: 'Namespaces: wiring that applications share'
description: 'Shorten a long wiring table in Rust: give components a path, wire a whole path in one entry, and let several applications share their entries.'
sidebar_label: 'Overview'
sidebar_position: 0
---

# Namespaces

The [wiring table](../wiring/index.md) of a large application gets long, and a second application
often repeats most of it. With the constructs on this page, [Context-Generic Programming
(CGP)](/docs/) gives components a path, so that one entry can serve many of them. Applications can
also share entries, under the name of a namespace.

## Example

A shop calculates the tax and the discount of a price, and prints prices. `#[prefix]` puts each of
these components at a path:

```rust
use cgp::prelude::*;

#[cgp_component(TaxCalculator)]
#[prefix(@shop.price in DefaultNamespace)]
pub trait CanCalculateTax {
    fn tax(&self, cents: u64) -> u64;
}

#[cgp_component(DiscountCalculator)]
#[prefix(@shop.price in DefaultNamespace)]
pub trait CanCalculateDiscount {
    fn discount(&self, cents: u64) -> u64;
}

#[cgp_component(PriceFormatter)]
#[prefix(@shop.text in DefaultNamespace)]
pub trait CanFormatPrice {
    fn format_price(&self, cents: u64) -> String;
}
```

One [provider](/docs/reference/glossary#provider), `StandardPrices`, implements both components of
`@shop.price`:

```rust
pub struct StandardPrices;

#[cgp_impl(StandardPrices)]
impl TaxCalculator {
    fn tax(&self, cents: u64) -> u64 {
        cents / 5
    }
}

#[cgp_impl(StandardPrices)]
impl DiscountCalculator {
    fn discount(&self, _cents: u64) -> u64 {
        0
    }
}

#[cgp_impl(new FormatEuro)]
impl PriceFormatter {
    fn format_price(&self, cents: u64) -> String {
        format!("{}.{:02} €", cents / 100, cents % 100)
    }
}
```

The application joins the namespace, and then wires the two paths:

```rust
pub struct WebShop;

delegate_components! {
    WebShop {
        namespace DefaultNamespace;

        @shop.price: StandardPrices,
        @shop.text: FormatEuro,
    }
}
```

`WebShop.tax(1000)` returns `200`, and `WebShop.format_price(1999)` returns `"19.99 €"`. The entry
for `@shop.price` serves two components. It also serves a third one that you add under this path
later, if `StandardPrices` implements it.

## How a component is found

`#[prefix]` adds a route to `DefaultNamespace`, a namespace that comes with CGP. The route says
where the component is wired, and names no provider. For the call of `WebShop.tax(1000)`, the
compiler then takes these steps:

1. `WebShop` has joined `DefaultNamespace`, which has a route for `TaxCalculatorComponent`.
2. The route leads to the path `@shop.price.TaxCalculatorComponent`.
3. The table of `WebShop` has an entry for `@shop.price`. An entry covers every longer path, so
   `StandardPrices` runs.

[Namespaces](/docs/concepts/namespaces) explains the design behind these steps.

## A table that applications join

Every application of this shop prints prices in the same way. `cgp_namespace!` defines a namespace
with this entry. It inherits the routes of `DefaultNamespace`:

```rust
cgp_namespace! {
    new ShopNamespace: DefaultNamespace {
        @shop.text: FormatEuro,
    }
}
```

Each application joins it, and adds its own choice for the rest:

```rust
pub struct SalePrices;

#[cgp_impl(SalePrices)]
impl TaxCalculator {
    fn tax(&self, cents: u64) -> u64 {
        cents / 5
    }
}

#[cgp_impl(SalePrices)]
impl DiscountCalculator {
    fn discount(&self, cents: u64) -> u64 {
        cents / 10
    }
}

pub struct Kiosk;

delegate_components! {
    Kiosk {
        namespace ShopNamespace;

        @shop.price: StandardPrices,
    }
}

pub struct Outlet;

delegate_components! {
    Outlet {
        namespace ShopNamespace;

        @shop.price: SalePrices,
    }
}
```

## Entries are final

An application cannot replace an entry of the namespace that it joins. Suppose that `Market` joins
`ShopNamespace`, and adds `@shop.text: FormatCents`. The path then has two entries, and Rust has no
rule by which one of them wins. [`cargo cgp check`](/docs/tooling/cargo-cgp/check) reports the
conflict:

```text
error[E0119]: [CGP-E011] conflicting wiring: `Market` wires `@shop.text`, which `ShopNamespace` already covers
```

The same holds for two entries of one table, where one path begins with the other. Next to
`@shop.price`, an entry for `@shop.price.DiscountCalculatorComponent` is refused too. In a
namespace, bind only what all applications agree on, and leave every other path to them.

## When to use it

A short table that one application uses needs no namespace. The constructs become useful in these
cases:

| You have | Write |
| --- | --- |
| A table that is too long to read | [`#[prefix]`](./prefix.md) on the components, and their paths in the table |
| Components that always change together | One entry for the path that they share, as `@shop.price` above |
| Entries that several applications repeat | A [`cgp_namespace!`](./cgp_namespace.md) that they join |
| Abstract types that several applications share | [One prefix and one table for the types](../abstract-types/index.md#types-that-several-contexts-share) |
| A provider for each type, which should bring its own entry | [`#[default_impl]`](./default_impl.md) |
| One component with a provider for each type, in a single table | [`open`](../wiring/delegate_components.md#choosing-a-provider-per-type-the-open-statement), without a prefix |

**Choose a prefix by what an application may want to replace alone.** Other crates write the path
into their tables, so a later change is expensive. An application might take its passwords from a
database, for example, and keep `String` as the type of a user's name. Give the types a path of
their own then, such as `@app.auth.types` beside `@app.auth`.

**Keep routes and providers apart.** Put the prefixes into `DefaultNamespace`, and the providers
into a namespace that inherits it. A second set of providers can then use the same paths.

## Rules for the group

- **Imports:** `cgp_namespace!`, `#[prefix]`, `#[default_impl]`, `Path!`, and `DefaultNamespace` are
  in the prelude. `DefaultImpls1`, `DefaultImpls2`, and `RedirectLookup` come from
  `cgp::core::component`.
- **A table joins one namespace,** in a statement before its entries.
- **A component with a prefix is wired at its path.** After `namespace DefaultNamespace;`, an entry
  for the plain `PriceFormatterComponent` conflicts with the route (`E0119`), and so does `open`.
- **A path without a provider compiles.** Write a
  [`check_components!`](../checking/check_components.md) with the names of the components. Without
  the entry for `@shop.text`, it reports the path:

  ```text
  error[E0277]: [CGP-E001] missing wiring for `@shop.text.PriceFormatterComponent` on `WebShop`
  ```

- **A shared table can stand behind a path,** as `@shop: ShopComponents`. If its own keys are paths,
  it needs the line `namespace DefaultNamespace;` as well. With the plain names of components as
  keys, it does not.
- **A crate can add a route for its own components to any namespace.** An entry for a path has to
  stand in the crate of the namespace, by Rust's [orphan
  rule](/docs/reference/glossary#orphan-rule). In another crate, define a namespace that inherits
  the first one, and add the entry there.

## The constructs

You write these in your own code:

| Construct | What it does |
| --- | --- |
| [`#[prefix]`](./prefix.md) | Gives a component a path in a namespace |
| [`cgp_namespace!`](./cgp_namespace.md) | Defines a namespace with entries of its own |
| [`#[default_impl]`](./default_impl.md) | Lets a provider add its own entry |
| [`DefaultNamespace`](./default_namespace.md) | The namespace that comes with CGP |
| [`DefaultImpls1`](./default_impls1.md) | Holds a default provider for single types |
| [`DefaultImpls2`](./default_impls2.md) | Holds a default provider for pairs of types |

These stand behind them. You meet them in expansions and errors:

| Construct | What it does |
| --- | --- |
| [`RedirectLookup`](./redirect_lookup.md) | The provider that looks a component up at a path |
| [`Path!`](./path.md) | Writes a path where a type is expected |
| [`PathCons`](./path_cons.md) | The type behind a path |
| [`ConcatPath`](./concat_path.md) | Joins two paths |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
