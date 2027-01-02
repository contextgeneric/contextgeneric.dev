---
title: 'IsProviderFor — what a provider needs'
description: 'The CGP marker trait that lets an error name what a provider lacks: how to read it there, its parameters, and who writes its impls.'
sidebar_label: 'IsProviderFor'
sidebar_position: 4
slug: /reference/traits/wiring/is_provider_for
---

# `IsProviderFor`

`IsProviderFor` holds for a [provider](/docs/reference/glossary#provider) that has everything it
needs from a type, in [Context-Generic Programming (CGP)](/docs/). The macros write its impls, and
you meet its name when a [check](./index.md) fails. You can ask for it by hand:

```rust
use cgp::core::component::IsProviderFor;
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) -> String {
        format!("Hello, {name}!")
    }
}

#[derive(HasField)]
pub struct Person {
    pub name: String,
}

pub fn assert_provider()
where
    GreetHello: IsProviderFor<GreeterComponent, Person>,
{
}
```

The bound holds because `Person` has the field that `GreetHello` reads. It needs no table.
[`#[check_providers]`](./check_components.md#checking-each-provider-instead-of-the-context) writes
the same bound for you.

## Forms

```rust
pub trait IsProviderFor<Component: ?Sized, Context, Params: ?Sized = ()> {}
```

`Self` is the provider, `Component` the key, and `Context` the type that the provider would serve.
`Params` has the other parameters of the trait:

| Trait | `Params` |
| --- | --- |
| `CanGreet` | `()` |
| `CanCalculateArea<Shape>` | `Shape` |
| `CanScale<Shape, Factor>` | `(Shape, Factor)` |
| `HasReference<'a, T>` | `(Life<'a>, T)`, with [`Life`](../type-level/life.md) |

One parameter stands alone. `(Rectangle,)` is another type than `Rectangle`, and a bound on it
fails.

## In an error

Read `GreetHello: IsProviderFor<GreeterComponent, Person>` as "`GreetHello` has what it needs from
`Person`". The trait stands between the failed check and its cause. These are three lines of rustc's
output for the check of a `Person` without the field `name`:

```text
error[E0277]: the trait bound `Person: CanUseComponent<GreeterComponent>` is not satisfied
help: the trait `HasField<Symbol<4, Chars<'n', Chars<'a', Chars<'m', Chars<'e', Nil>>>>>>` is not implemented for `Person`
note: required for `GreetHello` to implement `IsProviderFor<GreeterComponent, Person>`
```

The `help` names the cause, with the name of the field as a [type](../type-level/symbol.md).
[`cargo cgp check`](/docs/tooling/cargo-cgp/check) prints
``missing field `name` on `Person` `` for it.

## Expansion

Three macros write the parts that lead from a check to this cause:

- **[`#[cgp_component]`](../components/cgp_component.md#the-provider-trait)** makes `IsProviderFor`
  a supertrait of the provider trait.
- **[`#[cgp_impl]`](../components/cgp_impl.md)** and
  [`#[cgp_provider]`](../components/cgp_provider.md) write an empty impl of it beside each provider,
  with the same bounds.
- **[`delegate_components!`](../wiring/delegate_components.md#under-the-hood)** writes an impl for
  each entry, which passes the question on to the provider in the entry.

For a provider that wraps another, the empty impl also asks the inner one. With readable names, the
impl for a `ScaledArea<Inner>` with a field `scale` is:

```rust
impl<Context, Inner> IsProviderFor<AreaCalculatorComponent, Context, ()> for ScaledArea<Inner>
where
    CopyField: ValueGetter<Context, Symbol!("scale"), Value = f64>,
    Inner: IsProviderFor<AreaCalculatorComponent, Context, ()> + AreaCalculator<Context>,
{
}
```

So an error passes through the wrapper, and names what the inner provider lacks.

The marker exists because stable Rust does not always name the cause at the provider trait itself.
That trait has two impls that could apply, yours and the one that reads a table. With two, the
compiler can stop without saying why each one failed.

## Errors

**A provider impl without the macro** lacks the empty impl. It fails at once, and `cargo cgp check`
says so:

```text
error[E0277]: [CGP-E039] the impl of `Greeter` for `GreetByHand` is written without `#[cgp_provider]`
  = help: add `#[cgp_provider]` to the impl of `Greeter`, or write the provider with `#[cgp_impl]`
```

**A trait with a lifetime, and two wrappers.** This is an open bug. For a provider such as
`Wrap<Wrap<GetName>>` of a trait `CanName<'a, T>`, rustc stops at
`Wrap<GetName>: Namer<'_, App, u8>` and does not name what `GetName` lacks. The wiring itself works.
`cargo cgp check` names the cause, and so does a check with `#[check_providers(GetName)]`.

Source:
[`is_provider.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-component/src/traits/is_provider.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
