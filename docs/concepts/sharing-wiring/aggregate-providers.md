---
title: 'Reuse a group of wiring choices as one provider'
sidebar_label: 'Aggregate providers'
sidebar_position: 1
slug: /concepts/aggregate-providers
description: 'How a provider bundle records a group of wiring choices once, why a context delegates to it, and why a bundle must be checked through a real context.'
---

# Aggregate providers

A rectangle, a picture, and a floor tile all calculate their area and their perimeter from a width
and a height. In [Context-Generic Programming (CGP)](/docs/), each of the three names the same two
[providers](/docs/reference/glossary#provider) in its table. When one of the providers changes,
three tables change.

An **aggregate provider**, or bundle, is a table with a name of its own. It holds the two entries
once, and the other types point to it.

## Wiring a bundle

`delegate_components!` can give a wiring table to a provider type. The `new` keyword declares that
type alongside its table:

```rust
delegate_components! {
    new GeometryComponents {
        AreaCalculatorComponent: RectangleArea,
        PerimeterCalculatorComponent: RectanglePerimeter,
    }
}
```

The `GeometryComponents` name now stands for the choice of `RectangleArea` and `RectanglePerimeter`.
Its type is a zero-sized marker for delegation, so the program needs no bundle value to construct or
store. The data those providers operate on still belongs to whichever context uses the bundle.

A context adopts the group by delegating the relevant components to the bundle:

```rust
delegate_components! {
    Rectangle {
        [
            AreaCalculatorComponent,
            PerimeterCalculatorComponent,
        ]: GeometryComponents,
    }
}
```

`Rectangle` now uses the bundle's choice for both components. The picture and the tile have the same
entry, and a change in the bundle reaches all three.

## Delegating through a bundle

Delegation through a bundle preserves the original context. The compiler resolves
`rectangle.area()` through this chain:

1. `Rectangle` delegates `AreaCalculatorComponent` to `GeometryComponents`.
2. `GeometryComponents` delegates the same component to `RectangleArea`.
3. `RectangleArea` calculates the area using `Rectangle` as its context.

At the end of that chain, `RectangleArea` still reads `width` and `height` from `Rectangle`.
Passing through `GeometryComponents` has changed where the provider choice is recorded, while
leaving the source of its data intact. Another context can use the same chain if it satisfies
the provider's requirements.

The same delegation can continue through another bundle. At each step, the compiler follows the
next table while keeping the original context argument, until it reaches the provider that performs
the work. It resolves that chain at compile time, so adding a bundle does not add a runtime lookup.
[Type-level tables](./type-level-tables.md#prototype-chains) shows, in plain Rust, how a table asks
the table its entry names, as a bundle does here.

## Checking a bundle as a context

Checking a bundle as a context does not verify that an application can use it. In particular,
[`delegate_and_check_components!`](/docs/reference/macros/delegate_and_check_components) checks the
type receiving the table. Applied to `GeometryComponents`, it asks whether the bundle itself can
supply everything its providers require.

If those providers need nothing from their context, this check can pass without saying anything
about the intended application. If they need a field such as `width`, it can fail because the bundle
lacks that field, even though `Rectangle` supplies it. Either way, the check has treated
`GeometryComponents` as the context whose data the providers will use.

Because neither result answers whether an application can use the bundle, define bundles with
plain [`delegate_components!`](/docs/reference/macros/delegate_components) and check their
requirements against a context that will actually use them.

## Verifying a bundle

A check on `Rectangle` follows the bundle's delegation and checks the providers against
`Rectangle`'s fields and traits:

```rust
check_components! {
    Rectangle {
        AreaCalculatorComponent,
        PerimeterCalculatorComponent,
    }
}
```

Because the check starts from `Rectangle`, it follows the delegation chain with the same context
that a method call would use. It can therefore catch a missing requirement even when the provider
that needs it sits several nested bundles away.

`#[check_providers]` lets you check the bundle and an individual provider separately against the
same context. This helps locate a failure within a chain:

```rust
check_components! {
    #[check_providers(
        RectangleArea,
        GeometryComponents,
    )]
    Rectangle {
        AreaCalculatorComponent,
    }
}
```

The separate assertions ask whether `RectangleArea` and `GeometryComponents` can each supply this
component for `Rectangle`. Comparing their failures helps locate the broken layer, while keeping
the bundle in its intended role as a provider for that context.

## A bundle for a whole path

`Rectangle` lists the two components that it takes from the bundle. With twenty components, this
list would be long. Components can share a [path](./namespaces.md) instead, by the attribute
[`#[prefix]`](/docs/reference/attributes/prefix):

```rust
#[cgp_component(AreaCalculator)]
#[prefix(@app.geometry in DefaultNamespace)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_component(PerimeterCalculator)]
#[prefix(@app.geometry in DefaultNamespace)]
pub trait CanCalculatePerimeter {
    fn perimeter(&self) -> f64;
}
```

A context that joins the namespace gives the whole path to the bundle with one entry:

```rust
delegate_components! {
    Picture {
        namespace DefaultNamespace;

        @app.geometry: GeometryComponents,
    }
}
```

The bundle stays as it is, with the names of the components as its keys. A third component at the
same path needs an entry in the bundle, and none in `Picture`. The libraries for errors and logs are
used in this way: `UseAnyhowError` in `@cgp.core.error: UseAnyhowError` is a bundle.

A bundle can also choose [types](../core-ideas/abstract-types.md#one-choice-for-a-whole-program), so
that several applications agree on them.

## Bundles and namespaces

A [namespace](./namespaces.md) is the other way to share entries. A context joins it with one line,
and gets everything in it. A bundle is named in an entry, so the table still says which components
come from it. Another context can take one component from the same bundle and leave the rest.

Start with a bundle for a few components that belong together. A namespace is for the entries that
all your applications have in common.

## The limits of a bundle

- **A bundle is all or nothing for a path.** An entry for a component below `@app.geometry`
  conflicts with the entry for the path. To replace one provider of the bundle, list the components,
  and leave this one out.
- **The table no longer shows the provider.** To find the code behind `rectangle.area()`, a reader
  has to open the bundle too.
- **A bundle and a context look the same.** Both are types with a table, so nothing stops you from
  checking the wrong one. A name such as `GeometryComponents` shows what it is.

## Where to go next

- [Namespaces](./namespaces.md) is about tables that many contexts join.
- [Checking your wiring](../core-ideas/check-traits.md) explains what a check looks at.
- [Wiring](/docs/reference/wiring) in the reference has every form of an entry.
- *Comparison:* [Dynamic dispatch](/docs/comparisons/dynamic-dispatch) sets a call through a bundle
  beside the prototypes of JavaScript.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
