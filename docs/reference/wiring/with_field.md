---
title: 'WithField — read a field through WithProvider'
description: 'The alias WithProvider<UseField<Tag>>: a single-method getter reads the field Tag names, and a #[cgp_type] component takes that field''s type.'
sidebar_label: 'WithField'
sidebar_position: 8
slug: /reference/providers/with_field
---

# `WithField`

Wire a getter component to a named context field, through the `WithProvider` adapter.

## Overview

Under [Context-Generic Programming (CGP)](/docs/), a getter can read a field chosen in wiring, and
`WithField<Tag>` is the alias `WithProvider<UseField<Tag>>`. It implements a getter component by
reading the context field named by `Tag`, on a [**context**](/docs/reference/glossary#context), the
type the method runs on, by adapting the foundational [`UseField<Tag>`](../fields/use_field.md) getter through
the [`WithProvider`](./with_provider.md) layer. On a getter it reads the same field the plain
[`UseField`](../fields/use_field.md) provider does, and the two are interchangeable there. On a
[`#[cgp_type]`](../abstract-types/cgp_type.md) component only `WithField` works, and it sets the abstract
type to the field's type. Like every CGP provider, it carries no runtime value.

## Usage

`WithField` is not in the prelude. Import it from `cgp::core::field::impls`. It takes one type parameter,
the field tag, and appears as the value of a getter component's wiring entry:

```rust
use cgp::core::field::impls::WithField;

delegate_components! {
    Person {
        NameGetterComponent: WithField<Symbol!("first_name")>,
    }
}
```

The tag is a [`Symbol!`](../type-level/symbol.md) for a named field or an `Index<N>` for a tuple field, and
the context must have a [`HasField`](../fields/has_field.md) implementation for it. This reads the
`first_name` field exactly as wiring [`UseField<Symbol!("first_name")>`](../fields/use_field.md) would.

## Examples

A getter whose method name differs from the field it reads, wired through the alias:

```rust
use cgp::core::field::impls::WithField;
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
        NameGetterComponent: WithField<Symbol!("first_name")>,
    }
}

check_components! {
    Person {
        NameGetterComponent,
    }
}

pub fn demo() {
    let person = Person { first_name: "Alice".to_owned() };
    assert_eq!(person.name(), "Alice");
}
```

`WithField<Symbol!("first_name")>` expands to `WithProvider<UseField<Symbol!("first_name")>>`, so
`person.name()` reads the `first_name` field. The field name lives in the wiring, not in the trait.

The same alias gives a type component a field's type, which the plain `UseField` cannot:

```rust
#[cgp_type]
pub trait HasWidthType {
    type Width;
}

#[derive(HasField)]
pub struct Rectangle {
    pub width: f32,
}

delegate_components! {
    Rectangle {
        WidthTypeProviderComponent: WithField<Symbol!("width")>,
    }
}
```

`Rectangle`'s `Width` is `f32`, the type of its `width` field. `#[cgp_type]` generates a
`WithProvider` impl but no `UseField` impl, so
`WidthTypeProviderComponent: UseField<Symbol!("width")>` fails with `E0277`, while `UseField`'s own
`TypeProvider` impl serves it through `WithField`.

## When to use it

**Prefer the plain [`UseField<Tag>`](../fields/use_field.md) form on a getter.** It reads the same field and is
the value a [`#[cgp_getter]`](../fields/cgp_getter.md) component is normally wired to. **Reach for
`WithField` on a `#[cgp_type]` component** that should take a field's type, since only the
[`WithProvider`](./with_provider.md) route reaches `UseField` there.

For the common case of reading a field, an [`#[implicit]`](../fields/implicit.md) argument is
simpler than any getter provider. For a stored type that borrows to the getter's return type through
`AsRef`, use [`WithFieldRef`](./with_field_ref.md).

## Under the hood

`WithField<Tag>` is a type alias:

```rust
pub type WithField<Tag> = WithProvider<UseField<Tag>>;
```

The [`WithProvider`](./with_provider.md) adapter forwards a getter's provider-trait method to the inner
provider's foundational method, and [`UseField<Tag>`](../fields/use_field.md) is the foundational
[`FieldGetter`](../fields/field_getter.md) that reads the field at `Tag`. The generated `WithProvider`
impl that makes this work is shown on the [`WithProvider`](./with_provider.md) page.

## Related constructs

- [`WithProvider`](./with_provider.md) — the adapter this alias specializes.
- [`UseField`](../fields/use_field.md) — the inner provider it wraps, and the plain form to prefer.
- [`WithFieldRef`](./with_field_ref.md) — the sibling alias for a field borrowed through `AsRef`.
- [`#[cgp_getter]`](../fields/cgp_getter.md) — defines the getter component and generates the
  `WithProvider` impl.
- [`HasField`](../fields/has_field.md) and [`#[derive(HasField)]`](../fields/derive_has_field.md) — the
  field access it reads, keyed by [`Symbol!`](../type-level/symbol.md) or `Index<N>`.

The ideas behind it:

- [Impl-side dependencies](/docs/concepts/impl-side-dependencies) — value injection through a
  provider's own requirements, of which reading a field is the most common form.

## Source

- The alias:
  [`use_field.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/impls/use_field.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
