---
title: '#[derive_dyn] — a component as a trait object'
description: 'The attribute that generates a dyn-compatible trait for a CGP component, so a context can store its provider in a field and choose it at runtime.'
sidebar_label: '#[derive_dyn]'
sidebar_position: 1
slug: /reference/attributes/derive_dyn
---

# `#[derive_dyn]`

`#[derive_dyn]` is an attribute of [Context-Generic Programming (CGP)](/docs/) for a component whose
[provider](/docs/reference/glossary#provider) is [chosen at runtime](./index.md). It generates a
trait that Rust accepts as a trait object, and connects it to the component.

```rust
use cgp::core::component::UseDyn;
use cgp::prelude::*;

#[cgp_component(Greeter)]
#[derive_dyn]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[derive(HasField)]
pub struct App {
    pub name: String,
    pub greeter: Box<dyn DynGreeter<App>>,
}

delegate_components! {
    App {
        GreeterComponent: UseDyn<Symbol!("greeter")>,
    }
}
```

A call of `app.greet()` now runs the provider in the field `greeter`. [`AsDyn`](./as_dyn.md) turns a
provider into a value for that field.

## Forms

Write the attribute below [`#[cgp_component]`](../components/cgp_component.md), once for each
component:

- **`#[derive_dyn]`** names the generated trait `Dyn` and the provider trait's name, as
  `DynGreeter`.
- **`#[derive_dyn(AnnouncerObject)]`** gives the trait a name of your own, for a module that already
  has an item with the default name.

Three other trait macros do not take the attribute. [`#[cgp_type]`](../abstract-types/cgp_type.md)
and [`#[cgp_getter]`](../fields/cgp_getter.md) reject it with a message, and
[`#[cgp_auto_getter]`](../fields/cgp_auto_getter.md) drops it without one.

### Accepted traits

The methods have to fit a trait object and reach the context. The macro stops at the first item that
does not fit, with a message there:

| In the component | Accepted | Write instead |
| --- | --- | --- |
| A method with `&self` | Yes | |
| A method that returns a borrow, as `&str` or `Cow<'_, str>` | Yes; it borrows from the context | |
| A method without `self`, or with `&mut self`, `self`, or a typed `self` | No | `&self` |
| A method with a lifetime parameter | Yes | |
| A method with a type or const parameter, or an `impl Trait` argument | No | A concrete type, or a `dyn Trait` argument |
| A method that returns `impl Trait` | No | A concrete type, or a boxed `dyn Trait` |
| A method that returns `impl Future` | No | An `async fn`, as [below](#async-methods) |
| An associated type | Yes; the field names it, as `dyn DynTemplateRenderer<App, Output = String>` | |
| A generic associated type, or an associated const | No | |

### Components with parameters

The generated trait has the parameters of the component after the context. With the [`open`
statement](../wiring/delegate_components.md#choosing-a-provider-per-type-the-open-statement), each
value of a type parameter can have a field of its own:

```rust
#[derive(HasField)]
pub struct App {
    pub usd_formatter: Box<dyn DynPriceFormatter<App, Usd>>,
    pub eur_formatter: Box<dyn DynPriceFormatter<App, Eur>>,
}

delegate_components! {
    App {
        open PriceFormatterComponent;

        @PriceFormatterComponent.Usd: UseDyn<Symbol!("usd_formatter")>,
        @PriceFormatterComponent.Eur: UseDyn<Symbol!("eur_formatter")>,
    }
}
```

A lifetime parameter comes before the context. One value then serves every lifetime, when the field
has the type `Box<dyn for<'a> DynLabeler<'a, App>>`.

### Async methods

An `async fn` needs the [`async-trait`](https://docs.rs/async-trait) crate, which boxes its future.
Put that crate's attribute below `#[cgp_component]`:

```rust
#[cgp_component(Fetcher)]
#[async_trait::async_trait]
#[derive_dyn]
#[extend(Sync)]
pub trait CanFetch {
    async fn fetch(&self, url: &str) -> String;
}

#[derive(HasField)]
pub struct App {
    pub fetcher: Box<dyn DynFetcher<App> + Send + Sync>,
}
```

The crate makes each future `Send`, so the context has to be `Sync`.
[`#[extend(Sync)]`](../dependencies/extend.md) states this on the component. Each provider takes
`#[async_trait::async_trait]` and [`#[uses(Sync)]`](../dependencies/uses.md). The form
`#[async_trait::async_trait(?Send)]` needs neither `Sync` nor `Send`.

CGP's own [`#[async_trait]`](../components/async_trait.md) does not box the future. With it, the
macro accepts the component, and the field's type then fails with `E0038`,
`` the trait `DynFetcher` is not dyn compatible ``. The compile-errors page [explains the
message](../errors.md#a-trait-object-that-rust-refuses).

### A type of your own

The field also takes any type that implements the generated trait. Such a type can hold state, which
a provider cannot. This one implements the `DynNotifier` of the [group's
example](./index.md#example), and records what a test sends:

```rust
#[derive(Default)]
pub struct RecordingNotifier {
    pub sent: Mutex<Vec<String>>,
}

impl DynNotifier<App> for RecordingNotifier {
    fn notify(
        &self,
        _context: &App,
        recipient: &str,
        message: &str,
    ) -> Result<String, anyhow::Error> {
        self.sent.lock().unwrap().push(format!("{recipient}: {message}"));
        Ok("recorded".to_owned())
    }
}
```

The test keeps one `Arc<RecordingNotifier>` and puts a clone in the field. After the calls, it reads
`sent` from its own copy.

## Expansion

The attribute adds three items to those of `#[cgp_component]`. The first is the trait for the field.
It has the methods of the provider trait, each with a `&self` in front of the context:

```rust
pub trait DynGreeter<__Context__> {
    fn greet(&self, __context__: &__Context__) -> String;
}
```

Its `&self` is the stored value. When a method returns a borrow without a written lifetime, the
generated method takes the lifetime of the context. A type of your own therefore has to borrow from
the context there, and not from itself.

The second item implements this trait for `AsDyn` of every provider of the component:

```rust
impl<__Context__, __Provider__> DynGreeter<__Context__> for AsDyn<__Provider__>
where
    __Provider__: Greeter<__Context__>,
{
    fn greet(&self, __context__: &__Context__) -> String {
        <__Provider__ as Greeter<__Context__>>::greet(__context__)
    }
}
```

The third makes `UseDyn` a provider of the component. It reads the field, dereferences the pointer
in it, and calls the value:

```rust
impl<__Context__, __Tag__, __Value__, __Dyn__> Greeter<__Context__> for UseDyn<__Tag__>
where
    __Context__: HasField<__Tag__, Value = __Value__>,
    __Value__: ::core::ops::Deref<Target = __Dyn__>,
    __Dyn__: ?Sized + DynGreeter<__Context__>,
{
    fn greet(__context__: &__Context__) -> String {
        <__Dyn__ as DynGreeter<__Context__>>::greet(
            ::core::ops::Deref::deref(
                HasField::get_field(__context__, ::core::marker::PhantomData::<__Tag__>),
            ),
            __context__,
        )
    }
}
```

An [`IsProviderFor`](../checking/is_provider_for.md) impl with the same bounds follows, so that a
check can name a missing field. The supertraits and attributes of the component reach all of these
items, and the generated trait leaves out the default bodies of methods.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html), the argument
of the attribute is:

```text
DeriveDynArgs -> IDENTIFIER?
```

## Errors

**A return type that hides its lifetime.** A method that returns `Cow<str>` compiles in a component
without the attribute. With it, the error is `lifetime may not live long enough`, followed by two
that name the generated parameters `__Value__` and `__Dyn__`. Write the lifetime, as `Cow<'_, str>`.

Source:
[`derive_dyn/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/attributes/derive_dyn)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
