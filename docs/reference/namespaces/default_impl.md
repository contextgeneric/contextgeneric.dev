---
title: '#[default_impl] — a provider adds its entry'
description: 'Let a CGP provider register itself in a namespace, at a path or as the default for a type, so that its wiring stands beside its code.'
sidebar_label: '#[default_impl]'
sidebar_position: 3
slug: /reference/attributes/default_impl
---

# `#[default_impl]`

`#[default_impl]` lets a [provider](/docs/reference/glossary#provider) of [Context-Generic
Programming (CGP)](/docs/) add its own entry to a [namespace](./index.md). The entry then stands
beside the code of the provider, and no table has to name it.

```rust
use cgp::prelude::*;

#[cgp_component(Greeter)]
#[prefix(@app in DefaultNamespace)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

cgp_namespace! {
    new AppNamespace: DefaultNamespace
}

#[cgp_impl(new GreetHello)]
#[default_impl(@app.GreeterComponent in AppNamespace)]
impl Greeter {
    fn greet(&self) -> String {
        "Hello!".to_owned()
    }
}

pub struct App;

delegate_components! {
    App {
        namespace AppNamespace;
    }
}
```

`App.greet()` returns `"Hello!"`. As with [every entry of a
namespace](./index.md#entries-are-final), `App` cannot replace it.

## Forms

The attribute stands on a [`#[cgp_impl]`](../components/cgp_impl.md). It has a key, the word `in`,
and a namespace. Write one attribute for each entry, since a provider can have several.

### A path

A path binds the provider for every application that joins the namespace, as above. Write it in
full, with the key of the component and a segment for each of its type parameters, as
`@app.ShowerComponent.String`. It takes no brackets.

**The path has to stand in the crate of the namespace,** by Rust's [orphan
rule](/docs/reference/glossary#orphan-rule). In another crate, define a namespace that inherits the
first one, as `AppNamespace` does here with `DefaultNamespace`.

### A type

A type registers the provider as the default for this type. The namespace is then usually
[`DefaultImpls1`](./default_impls1.md) with the key of the component:

```rust
use core::fmt::Display;

use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;

#[cgp_component(Shower)]
#[prefix(@app in DefaultNamespace)]
pub trait CanShow<Value> {
    fn show(&self, value: &Value) -> String;
}

#[cgp_impl(new ShowString)]
#[default_impl(String in DefaultImpls1<ShowerComponent>)]
impl Shower<String> {
    fn show(&self, value: &String) -> String {
        value.clone()
    }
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
```

An application copies the defaults into its table with a
[loop](./cgp_namespace.md#copying-entries-with-a-loop), and adds the types that have none:

```rust
pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        for <Value, Provider> in DefaultImpls1<ShowerComponent> {
            @app.ShowerComponent.Value: Provider,
        }

        @app.ShowerComponent.u64: ShowWithDisplay,
    }
}
```

Such a key works in any crate that owns the component or the type.

### A component without a prefix

Its key alone is the key of the entry, as `#[default_impl(GreeterComponent in DefaultNamespace)]`.

### Generic providers

The key can contain the parameters of the impl, as `Vec<T>`, `&'a str`, `[u8; N]`, or
`@app.ShowerComponent.T`. Each parameter has to stand in the key. So `ShowWithDisplay` cannot
register for `String`, because nothing in the entry says what its `Value` is:

```text
error[E0207]: [CGP-E018] `#[default_impl]` cannot register `ShowWithDisplay` for `String`, because the provider's impl is generic over `Value`
```

Write this entry in the body of a [`cgp_namespace!`](./cgp_namespace.md) instead. A provider with a
name for its context, as `impl<Context> Shower<String> for Context`, fails in the same way. Use the
short form without `Context`.

## Expansion

Each attribute adds one impl, with the provider as its `Delegate`:

```rust
impl<__Components__> AppNamespace<__Components__> for Path!(@app.GreeterComponent) {
    type Delegate = GreetHello;
}

impl<__Components__> DefaultImpls1<ShowerComponent, __Components__> for String {
    type Delegate = ShowString;
}
```

`__Components__` stands for the table of the application. The macro adds it, so leave it out of the
attribute.

The impl takes over the parameters of the provider's impl, and not its `where` clause. What the
provider needs through `#[uses]`, `#[implicit]`, and similar attributes is therefore no obstacle.
The compiler asks for it once an application uses the provider.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html):

```text
DefaultImplArgs -> Key `in` NamespacePath

Key             -> Type | Path

Path            -> `@` PathSegment ( `.` PathSegment )*
PathSegment     -> Type

NamespacePath   -> TypePath GenericArgs?
```

The namespace can be any trait that has the table as its last parameter, and an associated type
`Delegate`.

## Errors

- **The plain key of a component with a prefix** conflicts with its route:

  ```text
  error[E0119]: [CGP-E013] conflicting wiring: `AppNamespace` wires component `GreeterComponent` directly, but it is redirected to `@app.GreeterComponent`
  ```

- **A path into a namespace of another crate** fails with `E0210`:

  ```text
  error[E0210]: [CGP-E022] cannot register the foreign path `@app.ShowerComponent.String` into the foreign namespace `DefaultNamespace`
  ```

- **A bare parameter as the type,** as `T`, `&'a T`, or `Box<T>` in `DefaultImpls1`, fails with
  `E0210` too. Register at a path, as `@app.ShowerComponent.T`.
- **Two providers for one key** conflict (`E0119`).

Three mistakes compile, and a check then reports the wiring as missing or wrong:

- **A path without the type parameter.** `@app.ShowerComponent in AppNamespace`, on a provider for
  `String`, is never found. In a table, the same key would cover every type.
- **A bound beside a parameter,** as in `impl<T: Debug> Shower<Vec<T>>`. For a `Vec` of another
  type, the default does not exist, and the error does not name `Debug`. Write the bound in a
  `where` clause. Only `?Sized`, and a bound that the type in the key needs itself, stay beside the
  parameter.
- **The attribute on `#[cgp_impl(Self)]`.** The impl is no provider, so there is nothing to
  register.

Source:
[`attributes/default_impl/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/attributes/default_impl)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
