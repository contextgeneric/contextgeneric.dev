---
title: 'Compile errors and how to read them'
sidebar_label: 'Compile errors'
sidebar_position: 90
description: 'The compile errors CGP code produces after macro expansion, how to read each one back to the mistake behind it, and what cargo cgp check makes of it.'
---

# Compile errors

A mistake in code written with [Context-Generic Programming (CGP)](/docs/) is usually reported by
the compiler, and not by a macro. CGP's macros expand to ordinary Rust, and the compiler then checks
code that you did not write. Its error can therefore name types that appear nowhere in your source.

This page has an entry for each kind of error that appears after the macros have run. An entry shows
the mistake, the message, and the change that fixes it. If you have an error in front of you, start
from [Find your error](#find-your-error).

## Run the checker first

**Run [`cargo cgp check`](/docs/tooling/cargo-cgp/check) in place of `cargo check` before you decode
a message.** `cargo cgp check` leads with the root cause for the classes it recognizes, and the tool
does not yet reshape every class. Where it keeps the compiler's text, the entry says so.

The messages on this page are output of `cargo cgp check`, apart from those introduced as the output
of `cargo check`, which come from stable Rust. Most quotes are shortened to the lines that matter,
without the location or the chain of requirements. A message with a code such as `[CGP-E001]` also
has an entry under [Error codes](/docs/tooling/cargo-cgp/error-codes).

## Checked and hidden errors

One mistake can produce two different errors, and only one of them names the cause. The reason is
that wiring is lazy. [`delegate_components!`](./wiring/delegate_components.md) records which
[provider](/docs/reference/glossary#provider) a [context](/docs/reference/glossary#context) uses,
and does not ask whether that provider has everything it needs. The question comes up later, in one
of two ways:

- **A check asks it.** [`check_components!`](./checking/check_components.md) makes the compiler
  prove that the context can use the component. When the proof fails, the message names the
  requirement that is missing.
- **A method call asks it.** The compiler then finds that the method does not apply, and reports
  that its "trait bounds were not satisfied". Stable Rust does not say which requirement failed. The
  cause is absent from the message, so reading it more closely does not help.

When plain `cargo check` gives you a confusing error, add a check beside the wiring. It turns the
second kind of error into the first. `cargo cgp check` finds the cause in both cases.

## Find your error

Match the compiler's code and the shape of the message. `__Context__` in a message is the name that
CGP's macros give the context of a definition.

| What the compiler says | What it usually means |
|---|---|
| `E0038` the trait `Dyn…` is not dyn compatible | [A trait object of a trait that cannot be one](#a-trait-object-that-rust-refuses) |
| `E0107` trait takes 0 generic arguments but 1 generic argument was supplied, or missing generics for trait | [The wrong half of a component](#naming-the-wrong-half-of-a-component) |
| `E0107`, `E0726` on a provider's header, with missing generics for struct `…Component` or an elided lifetime | [A provider header that names another key](#unresolved-wiring-names) |
| `E0107` missing generics for type alias | [A module's type without its context](#a-type-of-a-cgp-module) |
| `E0117`, `E0210` only traits defined in the current crate | [Wiring that belongs to another crate](#registering-into-a-namespace-you-do-not-own) |
| `E0119` conflicting implementations of `DelegateComponent<_>` | [Two joined namespaces](#joining-more-than-one-namespace) |
| `E0119` conflicting implementations of `__Check…` or `__CanUse…` | [A check that is listed twice](#mistakes-in-a-check) |
| `E0119` with a caret on a `#[cgp_auto_dispatch]` trait | [An impl that a dispatch macro already covers](#an-impl-beside-the-macros-own) |
| `E0119` any other | [Two entries for one key](#conflicting-entries), or [an entry for a key that a namespace binds](#overriding-something-a-namespace-already-binds) |
| `E0207` the type parameter is not constrained | [A generic that reaches nothing](#a-generic-that-reaches-nothing) |
| `E0220` associated type not found for `Self` or `__Context__` | [An abstract type that is not imported](#using-something-you-did-not-declare) |
| `E0271` type mismatch resolving `<… as HasField<…>>::Value` | [A field of another type](#when-a-field-has-another-type) |
| `E0271` type mismatch resolving another `<… as …>::…` | [Two decisions about one type](#when-two-decisions-disagree-about-a-type) |
| `E0275` overflow evaluating the requirement | [A lookup that never ends](#a-lookup-that-never-terminates) |
| `E0277` `App: CanUseComponent<…>` is not satisfied | [An unmet dependency](#unmet-dependencies). The `help:` below the headline names it |
| `E0277` `SomeProvider: IsProviderFor<…>` is not satisfied, at a check | [A provider for another type](#when-the-provider-serves-another-type), or [a check without parameters](#mistakes-in-a-check) |
| `E0277` the same, on a plain `impl` | [A provider impl without its macro](#a-provider-impl-written-without-its-macro) |
| `E0277` `__Context__: …` is not satisfied | [A dependency that is not declared](#using-something-you-did-not-declare) |
| `E0277` `PathCons<…>: DefaultNamespace<App>` is not satisfied | [Missing wiring](#missing-wiring) |
| `E0277` `UseDispatch: …` or `UseContext: …` is not satisfied, for an enum | [A variant without a provider](#a-variant-without-a-provider) |
| `E0277` is not the key of an abstract type | [A `type` statement for another name](#unresolved-wiring-names) |
| `E0277` the size for values of type `[u8]` cannot be known | [An `Option` of an unsized type](#a-field-type-shorthand-without-a-rule) |
| `E0277` `String: Copy`, `f64: Eq`, or another ordinary trait | [An ordinary Rust bound](#when-the-missing-bound-is-an-ordinary-rust-trait), or [a field that is read by value](#when-a-field-has-another-type) |
| `E0284` type annotations needed, for a module's type | [A module's type without its context](#a-type-of-a-cgp-module) |
| `E0308`, `E0609` on an associated type of a module's trait | [A module's type that is not open](#a-type-of-a-cgp-module) |
| `E0392`, `E0091` a parameter is never used, or `E0309` an associated type may not live long enough | [A parameter that a module's type does not use, or a bound that it lacks](#a-type-of-a-cgp-module) |
| `E0405`, `E0425`, `E0433` cannot find a trait or a type, in a definition | [A name the generated code cannot see](#a-name-the-generated-code-cannot-see) |
| `E0423`, `E0532` on a tuple struct of a module | [A module's type that is not open, or lacks its context](#a-type-of-a-cgp-module) |
| `E0425` cannot find type, in a wiring table or a provider's header | [An unresolved wiring name](#unresolved-wiring-names), or beside an `E0107`, [the wrong half of a component](#naming-the-wrong-half-of-a-component) |
| `E0428` the name `__Check…` is defined multiple times | [Two check tables in one module](#mistakes-in-a-check) |
| `E0521`, `E0597` with "this implies a `'static` lifetime", or `E0477` at a check | [An enum that borrows](#an-enum-that-borrows) |
| `E0576` cannot find associated type in trait | [An imported type that does not exist](#an-imported-type-that-does-not-exist) |
| `E0599` the method exists for a type of yours, but its trait bounds were not satisfied | [An unmet dependency](#unmet-dependencies), hidden by the call |
| `E0599` the same for `&__Context__`, or no function found for type parameter | [A dependency that is not declared](#using-something-you-did-not-declare) |
| `E0782` expected a type, found a trait | [A trait as a wiring key](#unresolved-wiring-names) |
| any code, on a type named `__Partial…` | [Extensible data](#extensible-data) |

## Unmet dependencies

The most common failure is a provider that needs something its context does not have. Here,
`GreetHello` needs a name, and `Person` has only an age:

```rust
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> &str;
}

#[cgp_impl(new GreetHello)]
#[uses(HasName)]
impl Greeter {
    fn greet(&self) {
        println!("Hello, {}!", self.name());
    }
}

#[derive(HasField)]
pub struct Person {
    pub age: u8, // `GreetHello` needs a `name`
}

delegate_components! {
    Person {
        GreeterComponent: GreetHello,
    }
}
```

**This program compiles.** Nothing has asked yet whether `GreetHello` can work with a `Person`.

### What you see

A check beside the wiring asks the question:

```rust
check_components! {
    Person {
        GreeterComponent,
    }
}
```

`cargo cgp check` then reports the missing field:

```text
error[E0277]: [CGP-E001] missing field `name` on `Person`
  --> src/main.rs:34:9
   |
34 |         GreeterComponent,
   |         ^^^^^^^^^^^^^^^^
   |
   = note: root cause: [CGP-E110] missing field `name` on `Person`
           this is required through the dependency chain:
             [CGP-E101] consumer trait impl `CanGreet` for context `Person`
             └─ [CGP-E102] provider trait impl `Greeter` with context `Person` for provider `GreetHello`
               └─ [CGP-E104] trait impl `HasName` for `Person`
                 └─ [CGP-E110] missing field `name` on `Person`
   = help: add the field `name: String` to `Person`
```

**The headline names the cause, and the `help` a fix.** The tree between them shows how the check
reached the field. `Person` can greet only through its provider `GreetHello`, which uses `HasName`,
which reads the field. Without the check, a call of `person.greet()` gives the same headline and the
same tree, under an `E0599`.

### What the raw compiler says

On the check, plain `cargo check` reports that `Person: CanUseComponent<GreeterComponent>` is not
satisfied. The cause is the first `help:` below that headline. It says that a `HasField` trait is
not implemented, and spells the name of the field as a type, `Symbol<4, Chars<'n', …>>`. The
`required for …` notes after it lead back to the check.

The message of the call is harder to read, because it leaves out the cause:

```text
error[E0599]: the method `greet` exists for struct `Person`, but its trait bounds were not satisfied
  --> src/main.rs:33:24
   |
22 | pub struct Person {
   | ----------------- method `greet` not found for this struct because it doesn't satisfy `Person: CanGreet` or `Person: Greeter<Person>`
...
33 |     Person { age: 30 }.greet();
   |                        ^^^^^ this is an associated function, not a method
```

Neither `HasName` nor the field appears in the rest of it. The advice to write `Person::greet()`
does not help either, since it concerns a function that the macro generated. rustc leaves out which
requirement failed because of [a limitation of its
own](https://github.com/rust-lang/rust/issues/61661), which affects every trait that is implemented
through a blanket impl.

### The fix

Give the context what the provider needs. For this program, that is a field `name: String`. If you
see only the `E0599`, add the check first, and read the cause there.

### When the derive is missing entirely

A struct can have the field and still fail, when it does not derive
[`HasField`](./fields/derive_has_field.md):

```text
error[E0277]: [CGP-E001] `HasField` not derived for field `name` of `Person`
   = help: add `#[derive(HasField)]` to `Person`
```

Plain `cargo check` shows the same error as for a missing field, with one line less. For a missing
field, its `help:` goes on to name a field that the struct does have. Without the derive, that line
is absent.

### When a field has another type

A provider can read a field as another type than the field has. In this example, the provider asks
for a pool of the context's own database type, `#[implicit] database: &Pool<Db>`. The context
chooses `Postgres`, and its field holds a `Pool<Sqlite>`:

```text
error[E0271]: [CGP-E004] field `database` on `App` has type `Pool<Sqlite>`, but `Pool<<App as HasDbType>::Db>` (`Pool<Postgres>`) is required
```

The message gives the required type twice. The first form shows that it comes from the abstract type
`Db`, and the second which type the context chose for `Db`. Change the field, or the type that the
wiring chooses for `Db`.

An owned argument, as `#[implicit] name: String`, has a rule of its own: it copies the field, so the
type has to be `Copy`. Plain `cargo check` says only that `String: Copy` is not satisfied:

```text
error[E0277]: [CGP-E001] the field `name` of `Person` is read by value, and `String` is not `Copy`
   = help: borrow the field, as `name: &str`, or clone it, as `#[implicit(CloneField)] name: String` with `use cgp::core::field::impls::CloneField;`
```

### When an abstract type is not bound

A provider that uses an [abstract type](/docs/reference/glossary#abstract-type) needs the context to
choose the type. A new context has this error until it has chosen each type that its components use:

```rust
delegate_and_check_components! {
    App {
        DoublerComponent: DoubleByAdding,
    }
}
```

```text
error[E0277]: [CGP-E001] the abstract type `Scalar` of `HasScalarType` is not bound on `App`
   = help: import `crate::scalar_type_provider::Scalar`, and write `type Scalar = ..;` in the wiring of `App`, before its entries
```

Plain `cargo check` names the key in place of the type. Its `help:` says that
`DelegateComponent<ScalarTypeProviderComponent>` is not implemented for `App`. Bind the type with a
[`type` statement](./wiring/delegate_components.md#the-type-statement), as `type Scalar = f64;`.

The chosen type also has to meet the bounds that the abstract type declares. With
`type Scalar: Copy;` in the trait, a context cannot choose `String`:

```text
error[E0277]: [CGP-E006] the abstract type `Scalar` of `HasScalarType` is bound to `String` on `App`, but it requires `Copy`
```

### When the missing bound is an ordinary Rust trait

A provider can ask for a trait of the standard library, such as `Scalar: Eq`, and the type that the
context chose may not have it. The tool keeps the compiler's headline here, since that already names
the cause:

```text
error[E0277]: the trait bound `f64: Eq` is not satisfied
  --> src/main.rs:31:9
   |
31 |         ScalarEqualityComponent: CompareScalars,
   |         ^^^^^^^^^^^^^^^^^^^^^^^ the trait `Eq` is not implemented for `f64`
   |
   = note: this is required through the dependency chain:
             [CGP-E101] consumer trait impl `CanCompareScalars` for context `App`
             └─ [CGP-E102] provider trait impl `ScalarEquality` with context `App` for provider `CompareScalars`
               └─ [CGP-E117] the trait bound `f64: Eq` is not satisfied
```

Reached by a method call, the same mistake gets a headline of the tool, with a `[CGP-E001]` before
the same words.

The message does not say where the `f64` comes from. Look for it in the context's wiring, here in
`type scalar_type_provider::Scalar = f64;`. Then choose a type that implements the trait, implement
the trait for a type of your own, or drop the bound when the provider can work without it.

### When two decisions disagree about a type

A provider can fix an [abstract type](./abstract-types/cgp_type.md) to a concrete one, as
`#[use_type(HasScalarType.{Scalar = f64})]`, while the context chooses another. Each of the two is
fine alone:

```text
error[E0271]: [CGP-E005] abstract type `Scalar` of `HasScalarType` on `Rectangle` is `u32`, but `f64` is required
  --> src/main.rs:28:9
   |
28 |         AreaCalculatorComponent: FixedArea,
   |         ^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: this is required through the dependency chain:
             [CGP-E101] consumer trait impl `CanCalculateArea` for context `Rectangle`
             └─ [CGP-E102] provider trait impl `AreaCalculator` with context `Rectangle` for provider `FixedArea`
               └─ [CGP-E116] abstract type `Scalar` of `HasScalarType` on `Rectangle` is `u32`, but `f64` is required
```

Plain `cargo check` gives the required type alone, and points at the trait that declares `Scalar`.
Choose the type that the provider needs, or wire a provider that works with yours.

A [`#[cgp_computer]`](./handlers/components/cgp_computer.md) function that returns a `Result`
disagrees in the same way when its error is not the context's error type. The message is then the
compiler's, on `Output`.

### When the provider serves another type

The wired type can be a provider of the component, but not for this context, or not for this
parameter. `GreetPerson` below is written as `impl Greeter for Person`, and a `Robot` wires it:

```text
error[E0277]: [CGP-E001] `GreetPerson` implements `Greeter` only for `Person`, not `Robot`
```

Plain `cargo check` says that `GreetPerson: IsProviderFor<GreeterComponent, Robot>` is not
satisfied. The useful line is further down, "expected `Person`, found `Robot`". Where that line says
"found `()`", look at [the check](#mistakes-in-a-check) instead. The same error appears in a
[pipeline of handlers](./handlers/index.md) when one step does not take what the step before it
returns.

### When the provider is a stack

With a [higher-order provider](./dependencies/use_provider.md), the tree shows which layer lacks
something. `ScaledArea<BaseArea>` has two layers, and each reads a field. When the inner layer lacks
its field, the tree passes through both providers:

```text
error[E0277]: [CGP-E001] missing field `base_area` on `Rectangle`
   = note: root cause: [CGP-E110] missing field `base_area` on `Rectangle`
           this is required through the dependency chain:
             [CGP-E101] consumer trait impl `CanCalculateArea` for context `Rectangle`
             └─ [CGP-E102] provider trait impl `AreaCalculator` with context `Rectangle` for provider `ScaledArea<BaseArea>`
               └─ [CGP-E102] provider trait impl `AreaCalculator` with context `Rectangle` for provider `BaseArea`
```

When the outer layer lacks its field, the tree has the line for `ScaledArea<BaseArea>` and none for
`BaseArea`. In both cases the wiring is right, and the context needs the field.

To test the layers one by one, name them in the `#[check_providers(...)]` attribute of
[`check_components!`](./checking/check_components.md). Each layer then gets a check of its own.

### When one mistake prints many errors

Several components can need the same missing thing. `cargo cgp check` reports them as one error, and
marks each check that it affects:

```text
error[E0277]: [CGP-E001] missing field `name` on `App`
  --> src/main.rs:56:9
   |
56 |         BazProviderComponent,
   |         ^^^^^^^^^^^^^^^^^^^^
57 |         BarProviderComponent,
   |         -------------------- also required here
58 |         FooProviderComponent,
   |         -------------------- also required here
   |
   = note: root cause: [CGP-E110] missing field `name` on `App`
```

Plain `cargo check` prints an error for each component, and more when the providers depend on one
another. Look for the one whose `help:` names something concrete that is missing, such as a field.
An error on `SomeProvider: SomeTrait<App>` only repeats it. If you cannot find the cause, check one
component by itself, or comment out entries until the error changes.

## Missing wiring

In the errors above, the lookup found a provider that could not do its work. It can also find no
provider at all. The usual case is a component with a [`#[prefix]`](./namespaces/prefix.md), which
sends the lookup to a path, and a context that has nothing at that path:

```rust
delegate_components! {
    App {
        namespace DefaultNamespace;
    }
}
```

```text
error[E0277]: [CGP-E001] missing wiring for `@app.GreeterComponent` on `App`
   = help: wire `@app.GreeterComponent` to a provider in the wiring of `App`
```

A component without a prefix that the context never wired gives the same message, with its key in
place of the path.

Plain `cargo check` writes the path as a list, and says that
`PathCons<Symbol<3, Chars<'a', _>>, _>: DefaultNamespace<App>` is not satisfied. Its `help:` lists
components that the namespace does know, which may include yours. The component is then registered,
and only the provider at the path is missing.

To fix it, add the entry `@app.GreeterComponent: GreetHello` to the context or to the namespace that
it joins. A provider can also register itself with
[`#[default_impl]`](./namespaces/default_impl.md). If you did wire the component, compare the path
in the message with the one in your table.

## Mistakes in a check

A check can fail although the wiring is right, because the check itself asks the wrong question.
This happens with a component that has a type parameter, whose entry has to say which types to
check:

```rust
delegate_and_check_components! {
    App {
        AreaCalculatorComponent: RectangleArea,
    }
}
```

```text
error[E0277]: [CGP-E060] the check of `AreaCalculatorComponent` on `App` names no parameters, so it checks the component at the unit parameters `()`
   = help: check it at the parameters its provider implements: `#[check_params(Rectangle)]`
```

Write `#[check_params(Rectangle)]` above the entry. In `check_components!`, write the type behind
the key, as `AreaCalculatorComponent: Rectangle`. With one type parameter, a provider that works for
every type passes the check at `()`, which then says nothing about the types you use.

These are the other mistakes of a check table:

| Message | Fix |
| --- | --- |
| `` [CGP-E062] the check of `GreetHello` on `App` names no component `` | Name the key of the component, as `GreeterComponent` |
| `` [CGP-E015] `check_components!` checks `GreeterComponent` twice for `App` `` | Remove one of the two entries |
| `` [CGP-E016] two `check_components!` tables in one module check `App` `` | Merge the tables, or name one of them with `#[check_trait(...)]` |

A missing field on a type that should not have it is another sign of a wrong check. When
`delegate_and_check_components!` defines a bundle of providers, as `new GreetBundle { … }`, it
checks the bundle as if it were a context. The message then asks for a field `name` on
`GreetBundle`. Define a bundle with `delegate_components!`, and check a context that uses it.

## Dispatch on an enum

[`UseDispatch`](./enum-dispatch/use_dispatch.md) and
[`#[cgp_auto_dispatch]`](./enum-dispatch/cgp_auto_dispatch.md) send each variant of an enum to code
for its payload. One variant that cannot be served makes the whole enum fail.

### A variant without a provider

Here, `Value` is an enum with the payloads `Text` and `Number`, and the context has no provider for
`Number`:

```rust
delegate_components! {
    App {
        open EncoderComponent;

        @EncoderComponent.Text: EncodeText,
        @EncoderComponent.Value: UseDispatch,
    }
}
```

```text
error[E0277]: [CGP-E001] missing wiring for `@EncoderComponent.Number` on `App`
   = help: wire `@EncoderComponent.Number` to a provider in the wiring of `App`
```

Plain `cargo check` prints two errors. The first, on `UseDispatch: Encoder<App, Value>`, does not
say which variant fails. The second does, as `UseContext: Encoder<App, Number>`.

Under `#[cgp_auto_dispatch]`, a payload needs an impl of the trait in place of a provider:

```text
error[E0599]: [CGP-E003] the payload `Square` of the variant `Square` does not implement `HasArea`
   = help: implement `HasArea` for `Square`: `#[cgp_auto_dispatch]` implements it for `Shape` by calling each variant's payload
```

Plain `cargo check` says only that the method `area` exists for `Shape`, and that its bounds are not
satisfied.

### An impl beside the macro's own

`#[cgp_auto_dispatch]` implements its trait for every type that CGP can take apart into variants. An
impl by hand can overlap that one. This happens for a payload from another crate, and for `Nil`, the
payload of a variant without fields:

```text
error[E0119]: [CGP-E023] `#[cgp_auto_dispatch]` implements `HasArea` for every extensible type, so the impl for `Nil` overlaps it
   = note: `Nil` belongs to another crate, which may make it an extensible type in a later version
   = help: give each fieldless variant a local payload struct, and implement `HasArea` for that struct, or dispatch the enum with `#[derive_dispatch]`
```

Give the variant a struct of your own, as `Empty(Empty)`, and implement the trait for that struct.
Hold a payload from another crate in a struct of your own in the same way. An impl for `UseDispatch`
by hand overlaps the one that `#[derive_dispatch]` writes, and there the type needs a provider of
its own.

### An enum that borrows

An enum with a lifetime can be dispatched by reference only when it lives for `'static`. The wiring
compiles, and the first call on borrowed data fails:

```rust
pub fn show(text: &str) -> String {
    Tag::Name(Name(text)).label()
}
```

```text
error[E0521]: borrowed data escapes outside of function
note: due to a current limitation of the type system, this implies a `'static` lifetime
```

Data that the function owns gives an `E0597` in its place, and a check of such an enum an `E0477`.
The tool keeps the compiler's text for all three. A check also gives the `E0477` for any other type
that borrows, such as `&'a str`, when its provider needs a `'static` type. At a call, the note
points at the macro, which is the sign of this mistake. Take the value itself, as `self`, or declare
a lifetime on the trait and borrow for it, as
`trait HasLabel<'a> { fn label(&'a self) -> String; }`.

## Structural wiring errors

The errors in this part concern the table itself: two entries that conflict, a name that does not
exist, or a lookup that never ends. Most of their carets point at the entries that need the change.

### Conflicting entries

A table has one provider for each key. Two entries for one key conflict, also when they are in
different blocks:

```text
error[E0119]: [CGP-E010] conflicting wiring: `Person` wires component `GreeterComponent` twice
  --> src/main.rs:27:9
   |
26 |         GreeterComponent: GreetHello,
   |         ---------------- first implementation here
27 |         GreeterComponent: GreetGoodbye,
   |         ^^^^^^^^^^^^^^^^ conflicting implementation for `Person`
```

Plain `cargo check` prints this conflict twice, because an entry becomes two impls. A note that
"downstream crates may implement" a trait can follow. It is part of the explanation, and not a
second mistake.

Keys can also conflict without being equal. A path covers every longer path that starts with it, so
`@AreaCalculatorComponent` and `@AreaCalculatorComponent.Rectangle` cannot both have an entry. That
conflict is a `[CGP-E011]`. Keep the short one when a single provider serves every type, and the
long ones otherwise. An entry for a component that `open` already sends to its paths is a
`[CGP-E013]`, and belongs at the path that the message names.

A provider that is declared twice gives an `E0428` on its name, with a caret on each declaration.

### Unresolved wiring names

A wiring table names a key and a provider, and both have to be in scope. The compiler's suggestions
for a wrong name often do not fit a table. For a consumer trait as the key, it proposes
`dyn CanGreet`:

```rust
delegate_components! {
    Person {
        CanGreet: GreetHello,
    }
}
```

```text
error[E0782]: [CGP-E040] the wiring key `CanGreet` is a consumer trait, but a key names a component
   = help: name its component instead: `GreeterComponent`
```

CGP's own keys are not in the prelude, so a statement such as `type Error = String;` needs an
import:

```text
error[E0425]: [CGP-E041] the abstract type `Error` is not in scope
help: import the abstract type
  |
1 + use cgp::core::error::error_type_provider::Error;
```

Plain `cargo check` offers other types called `Error` there, such as `std::fmt::Error`. With one of
those, the statement fails again, this time with "`std::fmt::Error` is not the key of an abstract
type".

The header of a provider names a key too, without showing it. `#[cgp_impl]` takes the name of the
provider trait and adds `Component`, so a module that imports only `Greeter` gets an error on a name
that is not in the code:

```text
error[E0425]: [CGP-E041] the component `GreeterComponent` is not in scope
   |
16 |     impl Greeter {
   |          ^^^^^^^
```

Import the key beside the trait, as [Importing the component
key](./components/cgp_impl.md#importing-the-component-key) shows.

The tool has a code for each kind of wrong name:

| Code | The name | Fix |
| --- | --- | --- |
| `[CGP-E038]` | a provider in `#[cgp_impl(GreetHello)]` that nothing declares | write `#[cgp_impl(new GreetHello)]` |
| `[CGP-E040]` | a consumer trait as a key | name its component |
| `[CGP-E041]` | a key that exists and is not imported | import it |
| `[CGP-E042]` | a key that does not exist, such as a guessed or misspelled one | use the name that the `help` gives |
| `[CGP-E043]` | a provider in an entry that nothing declares | declare it, or correct its name |
| `[CGP-E044]` | a type in a path that nothing declares | declare it, or write a lowercase name |
| `[CGP-E063]` | a name in a `type` statement that is not the key of an abstract type | import the key that the `help` names |
| `[CGP-E070]` | a header whose component has a key of another name | name the key in the attribute, as `#[cgp_impl(new UnitArea: AreaComponent)]` |

Correct the name before you read another error about the same context. An entry that does not
resolve can cause further errors where the context is used.

### Joining more than one namespace

A context can join one [namespace](./namespaces/cgp_namespace.md). Each of two would have an entry
for every key:

```text
error[E0119]: [CGP-E012] conflicting wiring: `App` joins both `NamespaceA` and `NamespaceB`, but a target type in `delegate_components!` can join only one namespace
```

Plain `cargo check` shows a `_` where the key would be, as `DelegateComponent<_>`. Define a
namespace that inherits one of the two, put the entries of the other into it, and join that one.

A `for` loop over a table counts as a namespace when its key is the loop's variable alone. Put the
variable into a path, as `@app.ShowerComponent.Key: Value`, and the loop no longer covers every key.

### Overriding something a namespace already binds

A context can add to a namespace, and cannot replace what the namespace binds. Here, `AppNamespace`
already has a provider at the path:

```text
error[E0119]: [CGP-E011] conflicting wiring: `App` wires `@app.GreeterComponent`, which `AppNamespace` already covers
  --> src/main.rs:35:10
   |
33 |         namespace AppNamespace;
   |                   ------------ first implementation here
34 |
35 |         @app.GreeterComponent: GreetGoodbye,
   |          ^^^^^^^^^^^^^^^^^^^^ conflicting implementation for `App`
```

A namespace that inherits another has the same limit, and its message names the two namespaces. Take
the entry out of the namespace where it is bound, and let each context or each child namespace give
its own.

A similar message appears when the key is only written in the wrong form. A component with a
[`#[prefix]`](./namespaces/prefix.md) has its entry at the path, and not under its bare key:

```text
error[E0119]: [CGP-E013] conflicting wiring: `App` wires component `GreeterComponent` directly, but it is redirected to `@app.GreeterComponent`
```

Write the path from the message as the key.

### Registering into a namespace you do not own

Rust lets a crate implement another crate's trait only for a type of its own. An entry of a
namespace is such an impl, so a crate cannot add one when neither the namespace nor the key is its
own:

```rust
#[cgp_impl(new RaiseByPanic)]
#[default_impl(@cgp.core.error.raiser.ErrorRaiserComponent.String in DefaultNamespace)]
```

```text
error[E0210]: [CGP-E022] cannot register the foreign path `@cgp.core.error.raiser.ErrorRaiserComponent.String` into the foreign namespace `DefaultNamespace`
   = help: own one end of the wiring: key it on a component defined in this crate, or register it from the crate that defines `DefaultNamespace`
```

Plain `cargo check` explains the rule for a parameter `__Components__`, which the macro wrote. For a
path, define a namespace of your own that inherits the other one, and register the entry there. A
path always counts as a type of another crate, also when it contains a type of yours.

A wiring table on another crate's type, such as `delegate_components! { Vec<u8> { … } }`, follows
the same rule. It works for a component of your own, under the component's key.

### A lookup that never terminates

[`UseContext`](./wiring/use_context.md) means "use what the context already has". As the only entry
for a component, it sends the lookup back to where it started:

```text
error[E0275]: [CGP-E020] the wiring for the consumer trait `CanGreet` on context `Person` never resolves, because the lookup leads back to itself
   = help: wire a provider in place of `UseContext`, which provides `Greeter` for `Person` by requiring `CanGreet` on `Person` again
```

Wire a provider that does the work itself. When the cycle runs through several components, a change
to another of their entries can also break it.

A lookup can also grow without repeating. A provider of `CanShow<T>` that needs `CanShow<Vec<T>>`
leads to a longer type at every step:

```text
error[E0275]: [CGP-E021] the wiring for the consumer trait `CanShow<u32>` on context `App` never resolves, because the lookup grows at every step (`CanShow<Vec<u32>>`, …)
```

Plain `cargo check` reports both as an overflow, and can advise you to raise the recursion limit. A
cycle and a growing lookup never end, so no limit is high enough for them. The advice is right only
for a lookup that gets shorter at every step, such as one over a very long list. Reached by a method
call, a cycle can appear in plain `cargo check` as the `E0599` of an [unmet
dependency](#unmet-dependencies).

Two namespaces that inherit from each other are a cycle too. Stable Rust rejects their definitions
with an `E0275`. `cargo cgp check` accepts the definitions alone, and reports an error once a
context joins one of them and is checked. Remove one of the two inheritances.

### A generic that reaches nothing

An entry can have a generic parameter of its own, as long as the parameter is part of the key. In
the provider alone, nothing decides which type it is:

```text
error[E0207]: [CGP-E019] the entry for `GreeterComponent` in the wiring of `App` binds `T`, but its key does not use it
  --> src/main.rs:19:10
   |
19 |         <T> GreeterComponent: GreetWith<T>,
   |          ^
   |
   = help: write a concrete type in place of `T` in `GreetWith<T>`, and remove `T` from the entry's generic parameters
```

Plain `cargo check` prints an `E0207` for each impl that the entry becomes, and its suggestions do
not compile. The same mistake has two other forms. A `for` loop whose key leaves out the loop's
variable is a `[CGP-E017]`. A [`#[default_impl]`](./namespaces/default_impl.md) on a provider that
is generic over a type is a `[CGP-E018]`, whose `help` asks for an impl for one type.

## Rejected macro output

In this part, a macro accepted a definition, and the Rust that it produced does not compile. Most of
these messages come from the compiler as they are.

### An imported type that does not exist

[`#[use_type]`](./abstract-types/use_type.md) replaces a name in your code with a longer path. It
cannot see which types the trait declares, so a misspelled name reaches the compiler:

```rust
#[cgp_fn]
#[use_type(HasScalarType.Scalr)]
pub fn get_scalar(&self) -> Scalr {
    todo!()
}
```

```text
error[E0576]: cannot find associated type `Scalr` in trait `HasScalarType`
   = help: rename `Scalr` to `Scalar` in the `#[use_type]` import from `HasScalarType` and in each use of `Scalr`
```

The caret points at the signature, but the import needs the change as well. Plain `cargo check`
suggests the signature alone, which leads to another error.

### A name the generated code cannot see

A macro can move a name to a place where it is not in scope.
[`#[impl_generics]`](./dependencies/impl_generics.md) adds a parameter to the generated impl, and
the generated trait does not have it. A return type appears on both:

```rust
#[cgp_fn]
#[impl_generics(Db: Database)]
pub fn fetch_row(&self, #[implicit] database: &Pool<Db>) -> Db::Row {
    todo!()
}
```

```text
error[E0433]: cannot find type `Db` in this scope
   |
11 | pub fn fetch_row(&self, #[implicit] database: &Pool<Db>) -> Db::Row {
   |                                                             ^^ use of undeclared type `Db`
```

The implicit argument may name `Db`, because it is not part of the trait's signature. Make the type
an [abstract type](./abstract-types/cgp_type.md), which every signature can name, or leave it out of
the return type. A `Db` by itself, without `::Row`, gives an `E0425` in place of the `E0433`.

Other definitions fail in the same way:

- **A type declared in the body** of a [`#[handle_error]`](./error-handling/handle_error.md)
  function cannot be named in `.raise_error::<E>()`. Declare it in the module.
- **A trait in an attribute of a [`#[cgp_module]`](./functions/cgp_module.md)** has to be imported
  inside the module's body, or it is an `E0405`.
- **An [open import](./abstract-types/use_type_open.md)** needs the type's name in scope beside the
  module's trait. Of the two paths that the compiler suggests, take the one without `_types`.

### A field-type shorthand without a rule

A getter or an implicit argument can read an `Option<&T>` from a field of type `Option<T>`. For a
type without a known size, such as `Path`, no such field can exist:

```rust
#[cgp_auto_getter]
pub trait HasConfigPath {
    fn config_path(&self) -> Option<&Path>;
}
```

```text
error[E0277]: the size for values of type `[u8]` cannot be known at compilation time
     |
   5 | #[cgp_auto_getter]
     | ^^^^^^^^^^^^^^^^^^ doesn't have a size known at compile-time
     |
     = help: within `Path`, the trait `Sized` is not implemented for `[u8]`
```

The headline names `[u8]`, which is what a `Path` consists of, and the caret points at the macro.
Read the type that owns the value, as `Option<&PathBuf>`.

### A trait object that Rust refuses

[`#[derive_dyn]`](./runtime-choice/derive_dyn.md) generates a trait for a field to hold, here
`DynFetcher`. An `async fn` in the component makes that trait unfit for a trait object:

```text
error[E0038]: the trait `DynFetcher` is not dyn compatible
 7 |     async fn fetch(&self, key: &str) -> String;
   |              ^^^^^ ...because method `fetch` is `async`
```

CGP's own `#[async_trait]` leaves the method an `async fn`. Use the attribute of the `async-trait`
crate in its place, on the component and on its providers. [Async
methods](./runtime-choice/derive_dyn.md#async-methods) shows its two forms.

When the note says "because associated function `fetch` has no `self` parameter", the field holds
the provider trait. Write `Box<dyn DynFetcher<App>>` in place of `Box<dyn Fetcher<App>>`, and ignore
the suggestions to change the function. A field that holds some other trait gives an `E0277` that
names the right one.

### A type of a CGP module

A struct or an enum in a [`#[cgp_module]`](./functions/cgp_module.md) can have fields of abstract
types, so the real type depends on the context. Code outside the module sees an opaque type until it
opens the import:

```rust
#[cgp_fn]
#[use_type(Amounts.Amount, HasQuantityType.Quantity)]
pub fn make_amount(&self, quantity: Quantity) -> Amount {
    Amount { quantity }
}
```

```text
error[E0308]: [CGP-E073] the module type `Amount` of `Amounts` is not open here
   = help: open it in the definition's `#[use_type]`, as `#[use_type(Amounts.{open Amount})]`
```

A field read from such a type is an `E0609`, "no field `quantity`", although the struct has the
field. The fix is the same [open import](./abstract-types/use_type_open.md). When the import itself
has wrong arguments, each place that builds or matches the type reports an `E0107` too, so correct
the one on the import.

In plain code, outside a CGP definition, the type's name needs its context:

```rust
pub fn double(amount: &Amount<App>) -> Amount<App> {
    Amount {
        quantity: amount.quantity * 2,
    }
}
```

```text
error[E0284]: [CGP-E074] the context of the module type `Amount` cannot be inferred
   = help: write the context after the type's name, as `Amount::<App>`
```

A tuple struct has an error of its own, an `E0423`, since Rust cannot call one through an alias.
Open it in a definition. In plain code, name the struct by its path, as
`amounts_types::Amount(quantity)`.

Inside the module, each type takes every parameter of [`#[generics(...)]`](./functions/generics.md),
whether it uses the parameter or not. One that a struct leaves out is an `E0392`, "type parameter
`T` is never used". Add a field of type `PhantomData<T>`, or move the type into another module. A
field that borrows an abstract type, as `&'a Currency`, needs [a bound on the
module](./functions/generics.md#borrowed-abstract-types), and is an `E0309` without it.

## Using something you did not declare

The body of a [`#[cgp_fn]`](./functions/cgp_fn.md) or a [`#[cgp_impl]`](./components/cgp_impl.md) is
compiled for any context. It can use only what the definition declares, even if your context has
more:

```rust
#[cgp_fn]
pub fn describe(&self, #[implicit] name: &str) -> String {
    format!("{name} ({})", self.get_count())
}
```

```text
error[E0599]: [CGP-E030] the trait `GetCount` is used but not declared as a dependency
   = help: declare it as a dependency with `#[uses(GetCount)]`
```

Plain `cargo check` describes this as a method that "exists for reference `&__Context__`", with
bounds that are not satisfied. `__Context__` in a message is the sign of an undeclared dependency.
The suggestions of the compiler do not work there, because they edit the generated code.

Each kind of dependency has its attribute:

| Message | Add |
| --- | --- |
| `` [CGP-E030] the trait `GetCount` is used but not declared as a dependency `` | `#[uses(GetCount)]` |
| `` [CGP-E031] the inner provider `InnerCalculator` is used but not imported `` | `#[use_provider(InnerCalculator: AreaCalculator)]` |
| `` [CGP-E035] the abstract type `Error` is used but not imported `` | `#[use_type(HasErrorType.Error)]` |
| `` [CGP-E036] the provider trait `Greeter` requires `HasName` of the context, but the provider `GreetHello` does not declare it `` | `#[uses(HasName)]` on the provider, also when its body does not use the trait |
| `` [CGP-E081] `.raise_error()` raises a source error type that `parse_port` does not declare `` | `#[handle_error(ParseIntError)]`, or the type at the call |

### Naming the wrong half of a component

A component has two traits. Callers use the [consumer
trait](/docs/reference/glossary#consumer-trait), `CanCalculateArea`, and a provider implements the
[provider trait](/docs/reference/glossary#provider-trait), `AreaCalculator`. A header with the first
one fails:

```text
error[E0107]: [CGP-E032] `CanCalculateArea` is a consumer trait, but a `#[cgp_impl]` provider must implement its provider trait `AreaCalculator`
  |
9 | impl CanCalculateArea {
  |      ^^^^^^^^^^^^^^^^
  |
  = help: change the impl header to target the provider trait: `impl AreaCalculator` (not `impl CanCalculateArea`)
```

Plain `cargo check` prints several errors for this one mistake. The `E0107` among them, "trait takes
0 generic arguments but 1 generic argument was supplied", is the one to follow.

The attributes need one half or the other as well. `#[use_provider]` takes the provider trait, and
the consumer trait there is a `[CGP-E034]`. `#[uses]` and `#[extend]` take the consumer trait, and
the provider trait there is a `[CGP-E037]`. A `#[cgp_impl]` for a trait that is no component at all
is a `[CGP-E033]`. Add [`#[cgp_component]`](./components/cgp_component.md) to the trait, or write a
plain `impl`.

### A provider impl written without its macro

An impl of a provider trait needs `#[cgp_impl]` or `#[cgp_provider]`, which write a second impl
beside it. Without either, the compiler misses that second one:

```text
error[E0277]: [CGP-E039] the impl of `Greeter` for `GreetHello` is written without `#[cgp_provider]`
   |
10 | impl<Context> Greeter<Context> for GreetHello {
   |                                    ^^^^^^^^^^
   |
   = help: add `#[cgp_provider]` to the impl of `Greeter`, or write the provider with `#[cgp_impl]`
```

Plain `cargo check` names the missing trait, `IsProviderFor`, and lists types that implement it.
That list does not lead to the fix.

## Extensible data

A builder keeps track of the fields it holds, and an extractor of the variants it has tried. Both do
so in a generated type whose name starts with `__Partial`. An operation that does not fit the
present state therefore does not compile:

```rust
let _ = Person::builder()
    .build_field(PhantomData::<Symbol!("first_name")>, "Alice".to_owned())
    .build_field(PhantomData::<Symbol!("first_name")>, "Bob".to_owned());
```

```text
error[E0271]: [CGP-E050] field `first_name` of `Person` is already set
```

Plain `cargo check` names the markers in place of the field, as
`<__PartialPerson<_, _> as UpdateField<_, _>>::Mapper == IsNothing`. Each parameter of the type
stands for one field, in the order of the struct. `IsPresent` marks a field that is set, and
`IsNothing` one that is not.

[Builder steps](./extensible-data/builder-functions/index.md) follow the same rule. A step that
reads a field has to come after the step that builds it:

```text
error[E0599]: [CGP-E051] field `config` of `App` is not set
   = help: set `config` first, with `build_config`
```

In the body of a [`#[cgp_builder]`](./extensible-data/builder-functions/cgp_builder.md), a step that
is called out of its chain's order is a `[CGP-E072]`, which names the step to call first.

The other messages of this family name the field, the variant, or the type in the same way:

| The message says that | Fix |
| --- | --- |
| a field is not set | set the field before `finalize_build()`, or add a step for it |
| a field is missing on the struct | add it to the struct, or correct its name |
| a variant is missing on an enum | add it, or cast to an enum that has it |
| a variant is not extracted | handle it before the match is finalized |
| a variant is already extracted | remove the second extraction |
| a type does not implement `HasFields` or a similar trait | add the derive that the `help` names, or `#[derive(CgpData)]` for all of them |

## The `[CGP-Exxx]` codes

`cargo cgp check` adds a code of its own to each message that it writes, and keeps the compiler's
code beside it. `rustc --explain` therefore still works. A code in the headline says what kind of
error it is. A code in the tree below says what one line of the tree stands for, and the last line
has the cause.

[Error codes](/docs/tooling/cargo-cgp/error-codes) has an entry for each of them. [Reading the
output](/docs/tooling/cargo-cgp/reading-output) explains the parts of a message, and [Checking your
wiring](/docs/concepts/check-traits) why a check finds what a call hides.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
