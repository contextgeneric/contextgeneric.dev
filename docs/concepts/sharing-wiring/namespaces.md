---
title: 'Share and inherit wiring with namespaces'
sidebar_label: 'Namespaces'
sidebar_position: 2
slug: /concepts/namespaces
description: 'How several Rust applications share one wiring table and differ in a few entries, how a component is found through its path, and why a shared entry is final.'
---

# Namespaces

An application and its tests often differ in a single [provider](/docs/reference/glossary#provider).
In [Context-Generic Programming (CGP)](/docs/), each has a wiring table, and the two tables repeat
everything else:

```rust
delegate_components! {
    App {
        GreeterComponent: GreetLoudly,
        FarewellComponent: SayGoodbye,
        AnnouncerComponent: AnnounceNews,
    }
}

delegate_components! {
    TestApp {
        GreeterComponent: GreetQuietly,
        FarewellComponent: SayGoodbye,
        AnnouncerComponent: AnnounceNews,
    }
}
```

With three entries, this does no harm. With thirty, it is easy to change one copy and forget the
other. A **namespace** is a table that several contexts join. It holds the entries that they have in
common, and each context adds the rest.

## A table that contexts join

The components first get a place in the shared table. `#[prefix]` gives a component a **path**, here
below `@app`:

```rust
#[cgp_component(Greeter)]
#[prefix(@app in DefaultNamespace)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_component(Farewell)]
#[prefix(@app in DefaultNamespace)]
pub trait CanSayFarewell {
    fn say_farewell(&self) -> String;
}

#[cgp_component(Announcer)]
#[prefix(@app in DefaultNamespace)]
pub trait CanAnnounce {
    fn announce(&self) -> String;
}
```

[`cgp_namespace!`](/docs/reference/macros/cgp_namespace) then defines the namespace, with the two
entries that do not differ:

```rust
cgp_namespace! {
    new AppDefaults: DefaultNamespace {
        @app.FarewellComponent: SayGoodbye,
        @app.AnnouncerComponent: AnnounceNews,
    }
}
```

Each context joins it, and adds its greeter:

```rust
pub struct App;

delegate_components! {
    App {
        namespace AppDefaults;

        @app.GreeterComponent: GreetLoudly,
    }
}

pub struct TestApp;

delegate_components! {
    TestApp {
        namespace AppDefaults;

        @app.GreeterComponent: GreetQuietly,
    }
}
```

The tables now show only the difference. A library can also publish such a namespace, with defaults
for applications that it does not know. This is called a preset, and needs nothing beyond what is
shown here.

## How a component is found

`AppDefaults` inherits from `DefaultNamespace`, a namespace that comes with CGP. The attribute
`#[prefix]` adds an entry there, which names no provider. It is a **redirect**: it says that the
greeter is found at the path `@app.GreeterComponent`. For a call of `App.greet()`, the compiler
takes these steps:

1. `App` has joined `AppDefaults`, which has the redirect for the greeter from its parent.
2. The redirect leads to the path `@app.GreeterComponent`.
3. The compiler looks the path up in the table of `App`, and finds `GreetLoudly`.

A redirect always leads back to the table of the context that makes the call, also when it comes
from a namespace two levels up. For this reason a namespace can leave a choice open, and each
context can make it.

All of this happens while the program is compiled. A namespace adds no cost to the running program.

## Who can add an entry {#registering-from-the-components-side}

`DefaultNamespace` belongs to the crate `cgp`, and the crate of the greeter still adds an entry to
it. Rust's [orphan rule](/docs/reference/glossary#orphan-rule) allows this because of the way in
which an entry is written. An entry of `App` is an impl for `App`. An entry of a namespace is an
impl for the component:

```rust
impl<Table> DefaultNamespace<Table> for GreeterComponent {
    type Delegate = RedirectLookup<Table, Path!(@app.GreeterComponent)>;
}
```

The namespace is a trait here, and `Table` stands for whichever context joins. So the crate that
defines a component can enter it into any namespace, once for every application.

A path such as `@app.GreeterComponent` is different. It is a type of the crate `cgp`, and not of the
crate that defines the greeter. Only the crate of a namespace can add an entry for a path to it. In
another crate, define a namespace that inherits the first one, as `AppDefaults` does, and add the
entries there.

## Shared entries are final {#overriding-a-bound-entry}

A context can add what its namespace leaves open. It cannot replace what the namespace has already:

```rust
delegate_components! {
    SilentApp {
        namespace AppDefaults;

        @app.GreeterComponent: GreetQuietly,
        @app.FarewellComponent: SayNothing,
    }
}
```

`AppDefaults` has an entry for the farewell, so this table is refused with `E0119`.
[`cargo cgp check`](/docs/tooling/cargo-cgp/check) names both sides:

```text
error[E0119]: [CGP-E011] conflicting wiring: `SilentApp` wires `@app.FarewellComponent`, which `AppDefaults` already covers
```

The reason is Rust's rule against overlapping impls. The line `namespace AppDefaults;` is one impl
for every key that the namespace has. The second entry is another impl for one of these keys, and
Rust has no rule by which the more specific impl wins. [Type-level
tables](./type-level-tables.md#prototype-chains) shows the same limit without CGP.

Put into a shared namespace only what all its contexts agree on. Where they fall into groups, give
each group a namespace that inherits the common one:

```rust
cgp_namespace! {
    new ProductionDefaults: AppDefaults {
        @app.GreeterComponent: GreetLoudly,
    }
}

cgp_namespace! {
    new TestDefaults: AppDefaults {
        @app.GreeterComponent: GreetQuietly,
    }
}
```

## One entry for a whole path {#presets-and-per-type-dispatch}

An entry covers every path that begins with it. A table can therefore wire `@app` as a whole, when
one [aggregate provider](./aggregate-providers.md) serves all the components below it:

```rust
pub struct SmallApp;

delegate_components! {
    SmallApp {
        namespace DefaultNamespace;

        @app: AppComponents,
    }
}
```

This also works for [abstract types](../core-ideas/abstract-types.md#one-choice-for-a-whole-program)
that several applications share.

A path can be longer than the name of a component. For a component with a type parameter, the type
follows the name, and each type can have an entry:

```rust
#[cgp_component(Shower)]
#[prefix(@app in DefaultNamespace)]
pub trait CanShow<Value> {
    fn show(&self, value: &Value) -> String;
}

pub struct ReportApp;

delegate_components! {
    ReportApp {
        namespace DefaultNamespace;

        @app.ShowerComponent.String: ShowText,
        @app.ShowerComponent.u64: ShowNumber,
    }
}
```

An entry for `@app.ShowerComponent` beside these two is refused, because it covers both of them. The
compiler looks up the whole path at once and needs a single answer.

Without a prefix, the statement `open` does the same in the table of one context:

```rust
pub struct Encoder;

delegate_components! {
    Encoder {
        open FormatterComponent;

        @FormatterComponent.String: FormatText,
        @FormatterComponent.u64: FormatNumber,
    }
}
```

`open` is a redirect too, from the component to a path with its own name. A component with a prefix
has a redirect already, and a second one conflicts with it (`E0119`). Write the entries for such a
component at its full path, as in `ReportApp`.

## The limits of a namespace

- **A context joins one namespace.** To use two sets of entries, let one namespace inherit the
  other.
- **Plan the open paths before others use the namespace.** To open an entry later, you have to
  remove it from the namespace, and then each context needs an entry of its own.
- **A path without a provider compiles.** The missing entry shows when the component is used. List
  the components of a context in a [check](../core-ideas/check-traits.md).
- **The choice is no longer in one place.** To find the provider of a component, a reader may have
  to follow a path through several tables. For a short table, writing every entry out stays clearer.

## Where to go next

- [Namespaces](/docs/reference/namespaces) in the reference says when to use one and how to choose a
  prefix, and has a page for each construct.
- [Aggregate providers](./aggregate-providers.md) are a simpler way to share a group of entries.
- [Type-level tables](./type-level-tables.md) shows in plain Rust how a trait works as a table.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
