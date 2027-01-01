---
title: 'Checking that the wiring is complete'
description: 'Find a missing field or trait beside a CGP wiring table and not at a distant call: check_components!, its variants, and the traits behind the errors.'
sidebar_label: 'Overview'
sidebar_position: 0
---

# Checking

A [wiring table](../wiring/index.md) compiles even when a provider in it lacks something. The
constructs on this page make the compiler look at the table of a type in [Context-Generic
Programming (CGP)](/docs/), and name what is missing.

## Example

`GreetHello` greets by the field `name`. `Person` chooses it, and the last block checks the choice:

```rust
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

delegate_components! {
    Person {
        GreeterComponent: GreetHello,
    }
}

check_components! {
    Person {
        GreeterComponent,
    }
}
```

Suppose that the field of `Person` was called `first_name`. The table would still compile, and the
check would fail. [`cargo cgp check`](/docs/tooling/cargo-cgp/check) prints the missing field first:

```text
error[E0277]: [CGP-E001] missing field `name` on `Person`
  = help: add the field `name` to `Person`
```

rustc reports the same mistake at the same place, and spells the name of the field as a type,
`Symbol<4, Chars<'n', …>>`.

## Why a table is not checked

An entry only records that `Person` uses `GreetHello`. The compiler asks what `GreetHello` needs
when something uses the trait, and not before. This lets you write a table in several blocks, and
share it between types that are defined elsewhere.

Without a check, the first use is a call such as `person.greet()`, which can stand in another file.
On stable Rust, the error at this call says that `its trait bounds were not satisfied` (`E0599`),
and does not mention the field. The compiler looks for a method there, and does not say why an impl
was left out. A check asks for a trait bound, and for a bound the compiler names the part that
fails. [Checking your wiring](/docs/concepts/check-traits) explains this further, and the [tutorial
on checking](/docs/tutorials/area-calculation/checking) fixes such an error step by step.

## What a check asks

A check of a component asks two questions about a type:

| Question | If not | What to do |
| --- | --- | --- |
| Does its table have an entry for the component? | ``missing wiring for `GreeterComponent` `` | Add the entry |
| Does the type have what the provider needs, and the providers behind it? | The missing field, type, or trait | Add what is missing, or choose another provider |

A passing check shows that the wiring is complete. Whether `greet` returns the right text is a
matter for a test.

## When to use it

Check each type that has a table, next to the table. The check is gone in the compiled program.
Which form fits depends on the table:

| You have | Write |
| --- | --- |
| A table with plain entries alone | [`delegate_and_check_components!`](./delegate_and_check_components.md), which checks each entry |
| A table with `open`, paths, or a namespace | `delegate_components!`, and a [`check_components!`](./check_components.md) beside it |
| A provider that wraps another, and an error somewhere in it | [`#[check_providers]`](./check_components.md#checking-each-provider-instead-of-the-context) with each of them |
| A field with [`UseDyn`](../runtime-choice/use_dyn.md), which can hold several providers | `#[check_providers]` with each provider that it may hold |

Leave these out of a check:

- **A [table that several types share](../wiring/index.md#a-table-that-several-types-share).** Check
  the types that use it. A check of the table itself passes without a meaning, or asks the table for
  the fields of your application.
- **A component that the type implements itself,** as `impl CanGreet for Person`. The trait works,
  and a check fails, because the table has no entry.

## Rules for the group

- **Imports:** both macros are in the prelude. `CanUseComponent` and `IsProviderFor` come from
  `cgp::core::component`.
- **Name a component by its key,** also behind `open` or in a namespace. For the entry
  `@AreaCalculatorComponent.Circle: CircleArea`, the check has the line
  `AreaCalculatorComponent: Circle`.
- **Name the types for a trait with parameters.** Without them, a check can pass and show nothing.
  The page of [`check_components!`](./check_components.md#parameters) has the details.

## The constructs

You write these in your own code:

| Construct | What it does |
| --- | --- |
| [`check_components!`](./check_components.md) | Checks the components that you list |
| [`delegate_and_check_components!`](./delegate_and_check_components.md) | Writes a table, and checks its plain entries |

These stand behind them, and you meet them in errors:

| Construct | What it does |
| --- | --- |
| [`CanUseComponent`](./can_use_component.md) | Holds for a type whose wiring of a component is complete |
| [`IsProviderFor`](./is_provider_for.md) | Holds for a provider that has what it needs from a type |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
