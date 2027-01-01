---
title: '#[prefix] — the path of a component'
description: 'Give a CGP component a path in a namespace, so that applications wire it there, alone or together with every other component under the same path.'
sidebar_label: '#[prefix]'
sidebar_position: 1
slug: /reference/attributes/prefix
---

# `#[prefix]`

`#[prefix]` gives a [component](/docs/reference/glossary#component) of [Context-Generic Programming
(CGP)](/docs/) a path in a [namespace](./index.md). An application that joins the namespace wires
the component at this path.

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

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @app.GreeterComponent: GreetHello,
    }
}
```

The attribute names no provider. Until a table has an entry for the path, the component is missing.
Only a use of the trait, or a [`check_components!`](../checking/check_components.md), reports this.

## Forms

The attribute stands on a trait with [`#[cgp_component]`](../components/cgp_component.md),
[`#[cgp_type]`](../abstract-types/cgp_type.md), or [`#[cgp_getter]`](../fields/cgp_getter.md). It
has a path, the word `in`, and a namespace:

- **The path** starts with `@`. Its segments are written as in [`Path!`](./path.md): `@app.auth` has
  two names, and `@Shop` is a type. It takes no brackets and no parameters.
- **The namespace** is [`DefaultNamespace`](./default_namespace.md), or one of your own from
  [`cgp_namespace!`](./cgp_namespace.md). It can be named through its module, and with arguments, as
  `in ListNamespace<u8>`.

**The macro adds the key of the component to the path.** `@app` therefore leads to
`@app.GreeterComponent`. If you write the key as well, the macro refuses the prefix:

```text
error: a prefix must not end in `GreeterComponent`: the macro adds the component's marker to the path
```

**Type parameters stand behind the key** in the table. A `CanShow<Value>` with the prefix `@app` has
entries such as `@app.ShowerComponent.String: ShowWithDisplay`. Lifetimes have no segment.

**A second attribute puts the component into another namespace.** In the same namespace, two of them
conflict (`E0119`), since a component has one route there.

In a table that does not join the namespace, the prefix has no effect. Such a table names the key
alone, as `GreeterComponent: GreetHello`.

## Paths of CGP's own components

CGP's components have these paths in `DefaultNamespace`:

| Path | Components |
| --- | --- |
| `@cgp.core.error` | The [error type](../error-handling/has_error_type.md) |
| `@cgp.core.error.raiser` | [`CanRaiseError`](../error-handling/can_raise_error.md) and [`CanRaiseErrorWithContext`](../error-handling/can_raise_error_with_context.md) |
| `@cgp.core.error.wrapper` | [`CanWrapError`](../error-handling/can_wrap_error.md) and [`CanWrapErrorWithContext`](../error-handling/can_wrap_error_with_context.md) |
| `@cgp.core.log.logger` | [`CanLog`](../logging/can_log.md) and [`CanLogWithContext`](../logging/can_log_with_context.md) |
| `@cgp.core.log.filter` | [`CanFilterLog`](../logging/can_filter_log.md) |
| `@cgp.core.log.fields` | [`HasCommonLogFields`](../logging/has_common_log_fields.md) |
| `@cgp.extra.handler` | The [handlers](../handlers/index.md) |
| `@cgp.extra.run` | The [runners](../handlers/components/runner.md) |
| `@cgp.extra.runtime` | The [runtime](../handlers/components/has_runtime.md) and its type |

One entry for `@cgp.core.error` therefore sets up all error handling, as
`@cgp.core.error: UseAnyhowError` does.

## Expansion

The attribute adds one impl to those of the component:

```rust
impl<__Components__> DefaultNamespace<__Components__> for GreeterComponent {
    type Delegate = RedirectLookup<__Components__, Path!(@app.GreeterComponent)>;
}
```

`__Components__` stands for the table of the application, so the impl serves all of them.
[`RedirectLookup`](./redirect_lookup.md) looks the path up in this table. The entry
`GreeterComponent => @app.GreeterComponent` in a `cgp_namespace!` gives the same impl.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html):

```text
PrefixArgs    -> Path `in` NamespacePath

Path          -> `@` PathSegment ( `.` PathSegment )*
PathSegment   -> Type

NamespacePath -> TypePath GenericArgs?
```

## Errors

- **The plain key beside the namespace.** In the table of `App`, `GreeterComponent: GreetHello`
  conflicts with the route:

  ```text
  error[E0119]: [CGP-E013] conflicting wiring: `App` wires component `GreeterComponent` directly, but it is redirected to `@app.GreeterComponent`
  ```

  `open GreeterComponent;` conflicts in the same way. Write the entries at the path.
- **A capital letter in the path.** `@App.GreeterComponent` starts with the type `App`, and not with
  the name `app`. It compiles, and a check reports `@app.GreeterComponent` as missing. `cargo cgp
  check` points to the similar key.
- **`#[prefix]` on a [`#[cgp_auto_getter]`](../fields/cgp_auto_getter.md)** does nothing, and gives
  no error. Such a trait has no component that a table could wire.

Source:
[`prefix.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/macros/cgp-macro-core/src/types/attributes/prefix.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
