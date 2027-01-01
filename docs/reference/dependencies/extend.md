---
title: '#[extend] — add a supertrait'
description: 'Give the callers of a CGP trait another trait along with it. On a function with #[cgp_fn], this attribute is the only way to add a supertrait.'
sidebar_label: '#[extend]'
sidebar_position: 3
slug: /reference/attributes/extend
---

# `#[extend]`

`#[extend(..)]` adds a [supertrait](/docs/reference/glossary#supertrait) to a trait that a macro of
[Context-Generic Programming (CGP)](/docs/) defines. Code that asks for the trait gets the
supertrait too, as a [promise](./index.md#needs-and-promises).

```rust
#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> &str;
}

#[cgp_fn]
#[extend(HasName)]
pub fn greeting(&self) -> String {
    format!("Hello, {}!", self.name())
}

fn print_greeting<T: Greeting>(person: &T) {
    println!("{} ({})", person.greeting(), person.name());
}
```

`print_greeting` asks for `Greeting` alone, and may call `name`. With `#[uses(HasName)]` in place of
`#[extend]`, that call fails with `E0599`.

## Forms

The attribute takes a list of bounds, as in `#[extend(HasName, CanCalculateArea)]`. It stands below
one of these macros:

- **[`#[cgp_fn]`](../functions/cgp_fn.md).** It is the only way to add a supertrait there, because a
  `where` clause of the function stays on the impl.
- **[`#[cgp_module]`](../functions/cgp_module.md),** for the trait of the module.
- **[`#[cgp_component]`](../components/cgp_component.md),
  [`#[cgp_type]`](../abstract-types/cgp_type.md), [`#[cgp_getter]`](../fields/cgp_getter.md), and
  [`#[cgp_auto_getter]`](../fields/cgp_auto_getter.md).** It means the same as
  `pub trait CanGreet: HasName` there. CGP code prefers the attribute, which reads like the import
  of a trait.

For a trait whose *type* stands in your signatures, such as
[`HasErrorType`](../error-handling/has_error_type.md), use
[`#[use_type]`](../abstract-types/use_type.md). It adds the supertrait as well, and lets you write
`Error` for the type.

On a component, each provider has to ask for the supertrait itself, even when its body does not use
it:

```rust
#[cgp_component(Greeter)]
#[extend(HasName)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
#[uses(HasName)]
impl Greeter {
    fn greet(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}
```

Without it, [`cargo cgp check`](/docs/tooling/cargo-cgp/check) reports:

```text
error[E0277]: [CGP-E036] the provider trait `Greeter` requires `HasName` of the context, but the provider `GreetHello` does not declare it
```

## Expansion

On a function, the bound stands on the trait and on the impl:

```rust
pub trait Greeting: HasName {
    fn greeting(&self) -> String;
}

impl<__Context__> Greeting for __Context__
where
    Self: HasName,
{
    fn greeting(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}
```

On a component, it becomes a supertrait of the trait that you wrote, and [a bound on the
context](../components/cgp_component.md#the-provider-trait) in the provider trait.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html), the argument
of the attribute is:

```text
ExtendArgs -> ( TypeParamBound ( `,` TypeParamBound )* `,`? )?
```

## Errors

**The attribute on a provider.** A `#[cgp_impl]` block defines no trait. Below it, the attribute
fails with ``cannot find attribute `extend` in this scope``, and each call of the trait in the body
with `E0599`. Both go away with `#[uses]` in its place.

Source:
[`function.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/macros/cgp-macro-core/src/types/attributes/function.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
