---
title: 'cgp_namespace! — define a shared table'
description: 'Define a wiring table that any number of CGP applications join, with entries, routes, and a parent, and copy entries into a table with a for loop.'
sidebar_label: 'cgp_namespace!'
sidebar_position: 2
slug: /reference/macros/cgp_namespace
---

# `cgp_namespace!`

`cgp_namespace!` defines a [namespace](./index.md) of [Context-Generic Programming (CGP)](/docs/): a
wiring table with a name, which any number of applications can join.

```rust
use cgp::prelude::*;

#[cgp_component(Greeter)]
#[prefix(@app in DefaultNamespace)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) -> String {
        "Hello!".to_owned()
    }
}

cgp_namespace! {
    new AppNamespace: DefaultNamespace {
        @app.GreeterComponent: GreetHello,
    }
}

pub struct App;

delegate_components! {
    App {
        namespace AppNamespace;
    }
}
```

`App.greet()` returns `"Hello!"`. The table of `App` names no provider, because the namespace has
one.

## Forms

### The header

- **`new`** declares the namespace, which becomes a public trait. Without `new`, the macro adds
  entries to a namespace that is declared elsewhere.
- **`: Parent`** takes over every entry of another namespace. It can be named through its module,
  and with arguments.
- **Parameters** stand in front of `new`, and the name repeats them, as
  `<T> new ListNamespace<T> { .. }`. They are lifetimes, or types with a known size. Write only
  parameters behind the name: `new ListNamespace<u32>` declares one that is called `u32`.
- **The braces** can be left out when there are no entries, as in
  `cgp_namespace! { new AppNamespace: DefaultNamespace }`.

The header takes no attribute, no doc comment, and no `pub`.

### Entries

An entry has one of two operators:

| Entry | What the namespace answers |
| --- | --- |
| `@app.GreeterComponent: GreetHello` | This provider |
| `@cgp.core.error => @app.error` | Look at the other path, in the table of the application |

The second one is a route. It moves every path below `@cgp.core.error`, so an application wires
`@app.error.raiser` in place of `@cgp.core.error.raiser`.

Keys have all the forms of [`delegate_components!`](../wiring/delegate_components.md#the-key-forms),
with their lists, brackets, and parameters. Entries take no attributes. The other forms of that
macro work here as well:

- **`type @app.types.width_type_provider::Width = u32;`** binds an abstract type for every
  application that joins.
- **`GreeterComponent -> AppComponents`** takes the provider from another table.
- **`open ShowerComponent;`** is the same as `ShowerComponent => @ShowerComponent`.
- **`for <T, Provider> in Other { .. }`** copies [entries of another
  namespace](#copying-entries-with-a-loop).
- **`namespace Other;`** compiles only without any entry beside it, and so does a loop with the
  plain variable as its key. Write `: Other` in the header instead.

### Joining

`namespace AppNamespace;` in the table of an application joins the namespace:

- **The name is a single word.** Import it first. It takes no arguments either. To join a namespace
  with a parameter, define one that inherits it, as `new ByteNamespace: ListNamespace<u8>`.
- **A table joins one namespace.** For the entries of a second one, use a loop.
- **The entries of the table fill the paths that the namespace leaves open.** For a path that it
  covers, a second entry conflicts.

An application can also implement a trait directly, as `impl CanGreet for App`, if neither the
namespace nor the table has a provider for its path.

### Copying entries with a loop

A `for` loop in a table reads the entries of a namespace, and writes one for each of them under a
key of your choice. `DefaultShowers` has an entry for two types here:

```rust
use core::fmt::{Debug, Display};

use cgp::prelude::*;

#[cgp_component(Shower)]
#[prefix(@app in DefaultNamespace)]
pub trait CanShow<Value> {
    fn show(&self, value: &Value) -> String;
}

#[cgp_impl(new ShowWithDisplay)]
impl<Value> Shower<Value>
where
    Value: Display,
{
    fn show(&self, value: &Value) -> String {
        value.to_string()
    }
}

#[cgp_impl(new ShowWithDebug)]
impl<Value> Shower<Value>
where
    Value: Debug,
{
    fn show(&self, value: &Value) -> String {
        format!("{value:?}")
    }
}

cgp_namespace! {
    new DefaultShowers {
        [String, u64]: ShowWithDisplay,
    }
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        for <Value, Provider> in DefaultShowers {
            @app.ShowerComponent.Value: Provider,
        }

        @app.ShowerComponent.bool: ShowWithDebug,
    }
}
```

The first variable stands for the key of an entry, and the second for its provider. These rules hold
for a loop:

- **The source** behind `in` is a namespace, also through its module or with arguments, as
  `in ListNamespace<u8>`. It can be [`DefaultImpls1`](./default_impls1.md) as well. A table of
  `delegate_components!` is no source.
- **The key** has to contain the first variable. With several type parameters, the others stand
  beside it, as `@app.ConverterComponent.Value.u64`.
- **The value** can be any provider. `ShowInBrackets<Provider>`, for example, wraps each one.
- **The entries** in the braces use `:` alone.

A `where` clause limits the loop to some of the keys:

```rust
for <Value, Provider> in DefaultShowers where Value: Copy {
    @app.ShowerComponent.Value: Provider,
}
```

`String` is not `Copy`, so the loop leaves it out. An entry of your own for `String` still conflicts
with this loop, because the standard library could make the type `Copy` one day. For a type or a
trait of your own crate, Rust can rule this out, and the entry compiles.

## Expansion

`new AppNamespace` declares a trait, and a struct that only the macro uses:

```rust
pub struct __AppNamespaceComponents;

pub trait AppNamespace<__Table__> {
    type Delegate;
}
```

An entry becomes an impl of the trait for its key. `__Table__` stands for the table that joins:

```rust
// @app.GreeterComponent: GreetHello
impl<__Table__, __Wildcard__> AppNamespace<__Table__>
    for PathCons<Symbol!("app"), PathCons<GreeterComponent, __Wildcard__>>
{
    type Delegate = GreetHello;
}

// @cgp.core.error => @app.error
impl<__Table__, __Wildcard__> AppNamespace<__Table__>
    for PathCons<
        Symbol!("cgp"),
        PathCons<Symbol!("core"), PathCons<Symbol!("error"), __Wildcard__>>,
    >
{
    type Delegate = RedirectLookup<
        __Table__,
        PathCons<Symbol!("app"), PathCons<Symbol!("error"), __Wildcard__>>,
    >;
}
```

`__Wildcard__` is the rest of a path. With it, an entry covers every longer path, and a route keeps
the rest. [`RedirectLookup`](./redirect_lookup.md) does the second lookup.

The parent gives one impl, for every key that it answers. The first bound leaves the other keys to
the entries of the namespace itself:

```rust
impl<__Table__, __Key__, __Value__> AppNamespace<__Table__> for __Key__
where
    __Key__: DefaultNamespace<__AppNamespaceComponents>,
    __Key__: DefaultNamespace<__Table__, Delegate = __Value__>,
{
    type Delegate = __Value__;
}
```

The statement `namespace AppNamespace;` and a loop each write an impl into the table of `App`:

```rust
// namespace AppNamespace;
impl<__Key__, __Value__> DelegateComponent<__Key__> for App
where
    __Key__: AppNamespace<App, Delegate = __Value__>,
{
    type Delegate = __Value__;
}

// for <Value, Provider> in DefaultShowers { @app.ShowerComponent.Value: Provider }
impl<__Wildcard__, Value, Provider>
    DelegateComponent<
        PathCons<Symbol!("app"), PathCons<ShowerComponent, PathCons<Value, __Wildcard__>>>,
    > for App
where
    Value: DefaultShowers<App, Delegate = Provider>,
{
    type Delegate = Provider;
}
```

Both also get an impl of [`IsProviderFor`](../checking/is_provider_for.md), as [every
entry](../wiring/delegate_components.md#under-the-hood) does.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html):

```text
CgpNamespace    -> Generics? `new`? NamespaceName ( `:` ParentNamespace )? ( `{` TableBody `}` )?

NamespaceName   -> IDENTIFIER GenericArgs?
ParentNamespace -> TypePath GenericArgs?
```

`TableBody` is that of [`delegate_components!`](../wiring/delegate_components.md#formal-grammar),
which also has the grammar of the `namespace` statement and the loop.

## Errors

**An entry for a path that the namespace covers** fails with `E0119`, and so does one in a namespace
that inherits it:

```text
error[E0119]: [CGP-E011] conflicting wiring: `App` wires `@app.GreeterComponent`, which `AppNamespace` already covers
```

**Two namespaces in one table** conflict, also when they share no key. Each statement is an impl for
every key:

```text
error[E0119]: [CGP-E012] conflicting wiring: `App` joins both `WebNamespace` and `ShopNamespace`, but a target type in `delegate_components!` can join only one namespace
```

A loop with the plain variable as its key, as `Value: Provider`, conflicts with a `namespace`
statement for the same reason.

**A loop** has these mistakes:

| Mistake | Error |
| --- | --- |
| A key without the variable, as `@app.ShowerComponent.String: Provider` | `E0207` |
| An entry beside the loop, for a key that it copies | `E0119` |
| Two loops with the same form of key, whatever they copy | `E0119` |

**A table in place of a namespace** fails at the whole call, which does not show the line. If
`DefaultShowers` were a struct with a table, the message would be:

```text
error[E0404]: expected trait, found struct `DefaultShowers`
```

Look for this name behind `namespace`, `in`, or the colon of a header.

**A cycle of parents,** as `new A: B` and `new B: A`, fails with `E0275` on stable Rust.
`cargo cgp check` does not report it at the definitions. It reports the `E0275` at a check of a
table that joins one of the two. A namespace that names itself as its parent is refused by the
macro.

**An unsized key is neither copied nor inherited.** An entry such as `str: ShowWithDisplay`
compiles, but neither a loop nor an inheriting namespace sees it. An entry at a path, as
`@app.ShowerComponent.str`, is inherited.

Source:
[`types/namespace/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/namespace)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
