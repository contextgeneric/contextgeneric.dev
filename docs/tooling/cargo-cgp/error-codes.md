---
title: 'cargo-cgp error codes: every CGP-E code explained'
sidebar_label: 'Error codes'
sidebar_position: 8
description: 'Look up any [CGP-Exxx] code cargo cgp check prints: what the message says, what mistake it means, how to fix it, and where the class is explained.'
---

# Error codes

`cargo cgp check` marks each message that it writes with a code such as `[CGP-E001]`. This page has
an entry for every code: the message, the mistake behind it, and the fix. The command belongs to
[`cargo-cgp`](./index.md), the error toolchain of [Context-Generic Programming (CGP)](/docs/).

If your message has no such code, look for it on the page of [compile
errors](/docs/reference/errors), which starts from what the compiler says. [Reading the
output](./reading-output.md) explains the parts of a message.

## How the codes work

The code of the compiler stays beside that of the tool. In `error[E0277]: [CGP-E001] …`, `E0277` is
Rust's own, so `rustc --explain E0277` still works.

**A code below 100 appears in a headline,** and says what kind of error it is. **A code from 101 on
appears in the tree below,** where it marks one line. `CGP-E101` to `CGP-E105` are steps on the way,
and the codes from `CGP-E110` on are causes. When a message has both kinds, look up the cause, which
leads to the fix.

In the messages on this page, a word in angle brackets, such as `<Context>`, stands for a name from
your code.

## A trait the context cannot use

Something that a trait needs is missing. The headline of the first three codes states the cause in
the words of the cause's own code. So the fix is in the entry of the last code in the tree.

### CGP-E001: consumer trait not implemented {#cgp-e001}

```text
[CGP-E001] missing field `height` on `Rectangle`
```

The context cannot use a component that a check, a call, or a bound expects it to use. Either the
component has no provider, or its provider needs something that the context lacks. The message lists
several causes of one kind together, as in
``missing fields `first_name` and `last_name` on `Person` ``. Causes of different kinds are counted
in place of that:

```text
[CGP-E001] the consumer trait `<Consumer>` is not implemented for context `<Context>`: 2 root causes
```

See [Unmet dependencies](/docs/reference/errors#unmet-dependencies).

### CGP-E002: provider trait not implemented {#cgp-e002}

```text
[CGP-E002] the provider trait `<ProviderTrait>` with context `<Context>` is not implemented for provider `<Provider>`
```

A provider that you named yourself does not serve the context, because one of its own requirements
is not met. You named it in `#[check_providers(...)]`, or in a call such as
`Add::try_compute(&App, …)`. The context's wiring does not matter for it. With a single cause, the
headline states that cause in place of this sentence. See [When the provider is a
stack](/docs/reference/errors#when-the-provider-is-a-stack).

A check of a context with a type parameter, as `<T> Shape<T>`, can give this message as well. The
cause then appears only in the lines below the headline.

### CGP-E003: another trait not implemented {#cgp-e003}

```text
[CGP-E003] the trait `<Trait>` is not implemented for context `<Context>`
```

A trait that is no component fails, because a component below it does. It can be the trait of a
[`#[cgp_fn]`](/docs/reference/macros/cgp_fn) or a
[`#[blanket_trait]`](/docs/reference/macros/blanket_trait), or one that you wrote over a consumer
trait. With a single cause, the headline states that cause.

### CGP-E004: field of another type {#cgp-e004}

```text
[CGP-E004] field `<field>` on `<Context>` has type `<actual>`, but `<expected>` is required
```

The field exists, and a provider reads it as another type. When that type comes from an [abstract
type](/docs/reference/glossary#abstract-type), the message gives both the type as written and the
type that it means, as in `` `Pool<<App as HasDbType>::Db>` (`Pool<Postgres>`) ``. Change the type
of the field, or the type that the wiring chooses. See [When a field has another
type](/docs/reference/errors#when-a-field-has-another-type).

### CGP-E005: abstract type that differs {#cgp-e005}

```text
[CGP-E005] abstract type `<Type>` of `<Trait>` on `<Owner>` is `<actual>`, but `<expected>` is required
```

The owner gives one type, and a provider needs another. The message says "associated type" for a
trait that [`#[cgp_type]`](/docs/reference/macros/cgp_type) did not define. Choose the required type
in the `type` statement that binds it now, or use a provider that works with yours. See [When two
decisions disagree about a type](/docs/reference/errors#when-two-decisions-disagree-about-a-type).

### CGP-E006: abstract type without its bound {#cgp-e006}

```text
[CGP-E006] the abstract type `<Type>` of `<Trait>` is bound to `<actual>` on `<Context>`, but it requires `<Bound>`
```

The trait declares the type with a bound, as `type Scalar: Copy;`, and the chosen type does not meet
it. Choose another type, or implement the bound for this one. When the message says that the type
`` is bound to its own key ``, a statement such as `type Scalar = Scalar;` means the key on both
sides. Write the path of your own type, as `type Scalar = units::Scalar;`.

## Conflicting wiring

Two entries conflict, and the compiler reports an `E0119`. Its two carets mark the entries. A
`<key>` in these messages reads as what it is, such as `` component `GreeterComponent` ``,
`` type `String` ``, or `` `@app.GreeterComponent` ``. See [Conflicting
entries](/docs/reference/errors#conflicting-entries).

### CGP-E010: one key wired twice {#cgp-e010}

```text
[CGP-E010] conflicting wiring: `<Context>` wires <key> twice
```

Two entries have the same key, in one table or in two. Two `#[default_impl]` registrations can do
this too. Remove one of them.

### CGP-E011: one key that covers another {#cgp-e011}

```text
[CGP-E011] conflicting wiring: `<Context>` wires <key>, which <source> already covers
```

The keys differ, and some lookup would match both. One can be a generic entry beside a specific one,
or a path that starts a longer path. The source can also be a namespace that binds the key. Remove
the covered entry, or narrow the one that covers it. See [Overriding something a namespace already
binds](/docs/reference/errors#overriding-something-a-namespace-already-binds).

### CGP-E012: two namespaces {#cgp-e012}

```text
[CGP-E012] conflicting wiring: `<Context>` joins both `<A>` and `<B>`, but a target type in `delegate_components!` can join only one namespace
```

Each of two statements has an entry for every key. They are two joins, or a join and a `for` loop
whose key is its variable alone. Join one namespace, and let it inherit the other. Put the key of a
loop into a path. See [Joining more than one
namespace](/docs/reference/errors#joining-more-than-one-namespace).

### CGP-E013: entry beside a redirect {#cgp-e013}

```text
[CGP-E013] conflicting wiring: `<Context>` wires <component> directly, but it is redirected to `<path>`
```

An entry has the plain key of a component, while `open`, a `=>` entry, or a namespace sends that key
to a path. Write the provider at the path that the message names. If another entry already has that
path, remove one of the two. See [Overriding something a namespace already
binds](/docs/reference/errors#overriding-something-a-namespace-already-binds).

### CGP-E014: one key redirected twice {#cgp-e014}

```text
[CGP-E014] conflicting wiring: `<Context>` redirects <component> twice, to `<path>` and to `<path>`
```

Two redirects serve one component. They can be two `open` statements, two `=>` entries, or an `open`
for a component that the namespace already sends to a path. Keep one.

## Tables of a wrong shape

Each of these mistakes is in the form of a table or of an entry. The compiler alone reports it on
generated code.

### CGP-E015: check that conflicts {#cgp-e015}

```text
[CGP-E015] `check_components!` checks `<entry>` twice for `<Context>`
```

Two checks ask for the same types. Other forms of the message say that a check
`` overlaps another one ``, that it `` conflicts with an impl that the program writes ``, or that
the table checks a provider `` more than once ``. Keep one of the checks. Remove an impl that you
wrote for the check's trait. See [Mistakes in a check](/docs/reference/errors#mistakes-in-a-check).

### CGP-E016: two check tables of one name {#cgp-e016}

```text
[CGP-E016] two `check_components!` tables in one module check `<Context>`
```

Each table defines a trait, named after its context, and a module cannot hold two of one name. Merge
the tables, or give one another name with `#[check_trait(...)]`. When both already have the same
name in that attribute, the message gives the name.

### CGP-E017: loop that skips its variable {#cgp-e017}

```text
[CGP-E017] the `for` loop in the wiring of `<Context>` binds `<T>`, but its key `<key>` does not use it
```

A loop writes one entry for each type in its table, so its key has to hold the variable for the
type. Write the variable into the key. See [A generic that reaches
nothing](/docs/reference/errors#a-generic-that-reaches-nothing).

### CGP-E018: registration of a generic provider {#cgp-e018}

```text
[CGP-E018] `#[default_impl]` cannot register `<Provider>` for `<key>`, because the provider's impl is generic over `<T>`
```

A [`#[default_impl]`](/docs/reference/attributes/default_impl) is for one key, and nothing in that
key chooses the parameter of the impl. Write the impl for the key alone. When the struct itself has
the parameter, put a type, a value, or a lifetime in its place.

### CGP-E019: entry that skips its parameter {#cgp-e019}

```text
[CGP-E019] the entry for `<key>` in the wiring of `<Context>` binds `<T>`, but its key does not use it
```

An entry such as `<T> GreeterComponent: GreetWith<T>` has a parameter that only the provider uses.
Nothing decides what `T` is. Write a concrete type in its place and remove the parameter, or use the
parameter in the key. See [A generic that reaches
nothing](/docs/reference/errors#a-generic-that-reaches-nothing).

## Endless lookups and forbidden impls

These tables are well formed, and still cannot work.

### CGP-E020: lookup that leads back to itself {#cgp-e020}

```text
[CGP-E020] the wiring for the consumer trait `<Consumer>` on context `<Context>` never resolves, because the lookup leads back to itself
```

The lookup needs something that it is already looking for, and the compiler reports an `E0275`. The
plain case is a component wired to [`UseContext`](/docs/reference/providers/use_context) on a
context that has no other implementation of it. Wire a provider that does not need the trait that it
provides.

Where it can, the `help` names the provider that leads the lookup back. When it names none, look at
these places:

- **The inner provider of a higher-order provider,** which can be `UseContext` by default.
- **The table of a bundle** that an entry names.
- **A second entry for the same component.** The output then has a `[CGP-E010]` beside this message.

Two namespaces that inherit from each other give this message too, and then the `help` does not
apply. See [A lookup that never terminates](/docs/reference/errors#a-lookup-that-never-terminates).

### CGP-E021: lookup that grows {#cgp-e021}

```text
[CGP-E021] the wiring for the consumer trait `<Consumer>` on context `<Context>` never resolves, because the lookup grows at every step (`<Larger>`, …)
```

Each step needs the trait for a larger type, as when a provider of `CanShow<T>` needs
`CanShow<Vec<T>>`. Wire a provider whose needs stay the same size. A higher recursion limit does not
help. See [A lookup that never terminates](/docs/reference/errors#a-lookup-that-never-terminates).

### CGP-E022: registration that belongs elsewhere {#cgp-e022}

```text
[CGP-E022] cannot register the foreign <key> into the foreign namespace `<Namespace>`
```

Both the namespace and the key belong to other crates, and Rust's [orphan
rule](/docs/reference/glossary#orphan-rule) forbids such an entry. Define a namespace of your own
that inherits the other one, and register the entry there. Or register it in the crate that defines
the namespace. See [Registering into a namespace you do not
own](/docs/reference/errors#registering-into-a-namespace-you-do-not-own).

### CGP-E023: impl beside the macro's own {#cgp-e023}

```text
[CGP-E023] `#[cgp_auto_dispatch]` implements `<Trait>` for every extensible type, so the impl for `<Type>` overlaps it
```

[`#[cgp_auto_dispatch]`](/docs/reference/macros/cgp_auto_dispatch) already covers the type, or would
once another crate adds CGP's derives to it. Remove an impl for the enum itself. For another type,
such as `String`, or `Nil` for a variant without fields, put a struct of your own into the variant,
and implement the trait for that. See [An impl beside the macro's
own](/docs/reference/errors#an-impl-beside-the-macros-own).

## A definition that declares the wrong trait

The body or the header of a definition names a trait that it did not declare, or the wrong one of
two.

### CGP-E030: trait not declared {#cgp-e030}

```text
[CGP-E030] the trait `<Trait>` is used but not declared as a dependency
```

The body calls a method on its context, and the definition does not say that it needs the trait. Add
[`#[uses(...)]`](/docs/reference/attributes/uses) with the trait, and with the arguments that the
message shows. Three cases have no `help`:

- **The trait has a lifetime or a constant.** Write the argument by hand, as
  `#[uses(TakeArray<3>)]`.
- **The trait is not in scope.** Import it first.
- **The provider calls its own component.** Call the method through the provider, as
  `<RunAll as Runner<Self>>::start(self)`.

See [Using something you did not
declare](/docs/reference/errors#using-something-you-did-not-declare).

### CGP-E031: inner provider not imported {#cgp-e031}

```text
[CGP-E031] the inner provider `<Inner>` is used but not imported
```

A higher-order provider calls its inner provider, and no bound says what that provider implements.
Add [`#[use_provider(Inner: AreaCalculator)]`](/docs/reference/attributes/use_provider), with the
component's arguments behind the trait. If the parameter is no provider but the type of a value, it
needs an ordinary bound in the `where` clause.

### CGP-E032: consumer trait in a provider's header {#cgp-e032}

```text
[CGP-E032] `<Consumer>` is a consumer trait, but a `#[cgp_impl]` provider must implement its provider trait `<ProviderTrait>`
```

Name the provider trait in the header, with the same arguments, as `impl AreaCalculator<Rectangle>`
for `impl CanCalculateArea<Rectangle>`. See [Naming the wrong half of a
component](/docs/reference/errors#naming-the-wrong-half-of-a-component).

### CGP-E033: trait that is no component {#cgp-e033}

```text
[CGP-E033] `#[cgp_impl]` can only implement a CGP component's provider trait, but `<Trait>` is not a CGP component
```

The trait in the header has no provider trait. Define it with
[`#[cgp_component]`](/docs/reference/macros/cgp_component), and name the provider trait in the
header. For an ordinary trait, write a plain `impl`.

### CGP-E034: consumer trait for an inner provider {#cgp-e034}

```text
[CGP-E034] `<Consumer>` is a consumer trait and cannot bound an inner provider; a higher-order provider imports its provider trait `<ProviderTrait>`
```

A context implements the consumer trait, and a provider the provider trait. Name the second one, as
in `#[use_provider(Inner: AreaCalculator)]`.

### CGP-E035: abstract type not imported {#cgp-e035}

```text
[CGP-E035] the abstract type `<Type>` is used but not imported
```

The definition uses `Self::Error` or a bare `Error`, and nothing says which trait the type comes
from. Import it with [`#[use_type(HasErrorType.Error)]`](/docs/reference/attributes/use_type), and
write the bare name. See [Using something you did not
declare](/docs/reference/errors#using-something-you-did-not-declare).

### CGP-E036: requirement not declared {#cgp-e036}

```text
[CGP-E036] the provider trait `<ProviderTrait>` requires `<Trait>` of the context, but the provider `<Provider>` does not declare it
```

The component requires a trait of every context, through
[`#[extend(...)]`](/docs/reference/attributes/extend) or `#[use_type(...)]`. Each provider has to
declare that trait too, even if its body never uses it. Add `#[uses(...)]`, or `#[use_type(...)]`
for an abstract type. Without a `help`, the requirement cannot be written as the message prints it.
Give an unnamed lifetime a name, write a closure's bound in a `where` clause, and write two traits
of one name by their paths.

### CGP-E037: provider trait as a dependency {#cgp-e037}

```text
[CGP-E037] `<ProviderTrait>` is a provider trait and cannot be a `#[uses]` dependency; a dependency names its consumer trait `<Consumer>`
```

A dependency is a trait of the context, so name the consumer trait, as `#[uses(CanCalculateArea)]`.
The same message appears for `#[extend]` and for `where Self: …`. Correct the name there, and leave
the attribute.

### CGP-E038: provider without a struct {#cgp-e038}

```text
[CGP-E038] the provider `<Provider>` is not declared
```

`#[cgp_impl(GreetHello)]` needs a struct `GreetHello` that exists. Write
`#[cgp_impl(new GreetHello)]`, which declares it.

### CGP-E039: provider impl without its macro {#cgp-e039}

```text
[CGP-E039] the impl of `<Trait>` for `<Provider>` is written without `#[cgp_provider]`
```

A plain `impl` lacks a second impl that CGP's macros write beside it. Add
[`#[cgp_provider]`](/docs/reference/macros/cgp_provider), or write the provider with
[`#[cgp_impl]`](/docs/reference/macros/cgp_impl). See [A provider impl written without its
macro](/docs/reference/errors#a-provider-impl-written-without-its-macro).

## Unresolved wiring names

A name in a table, or behind a provider's header, does not resolve. [Unresolved wiring
names](/docs/reference/errors#unresolved-wiring-names) shows these mistakes in code. A provider that
exists and is only not imported keeps the compiler's message, which suggests the import.

### CGP-E040: consumer trait as a key {#cgp-e040}

```text
[CGP-E040] the wiring key `<Consumer>` is a consumer trait, but a key names a component
```

Name the component, as `GreeterComponent` for `CanGreet`.

### CGP-E041: component not in scope {#cgp-e041}

```text
[CGP-E041] the component `<Component>` is not in scope
```

The component exists, and its key is not imported. A table can name the key, and so can the header
of a provider, without showing it: `impl Greeter` needs `GreeterComponent`. Import the key beside
its trait. An editor offers the import as a fix. The message has three other forms:

- **`` the abstract type `<Type>` is not in scope ``:** a `type` statement needs the same import.
- **`` the component `<Component>` is not in module `<module>` ``:** the header names its trait by a
  path through a module that does not have the key. Name the trait through the module that defines
  it, or export the key beside the trait.
- **`` the component `<Component>` is private in `<crate>` ``:** only that crate can change it, by
  exporting the key.

### CGP-E042: key that does not exist {#cgp-e042}

```text
[CGP-E042] the wiring key `<Key>` names no component
```

The key was misspelled, or guessed from the consumer trait, as `HasScalarTypeComponent`. A component
is named after its *provider* trait, as `ScalarTypeProviderComponent`. Write the name from the
`help`. If the table already has an entry for that component, remove this one. In a `type`
statement, the message says that
`` the name `<Name>` in a `type` statement names no abstract type ``.

### CGP-E043: provider not declared {#cgp-e043}

```text
[CGP-E043] the provider `<Provider>` wired for `<Key>` is not declared
```

The value of an entry does not exist, often through a misspelling. Declare the provider, or name
another. A `help` names one of the component's providers with a similar name.

### CGP-E044: type in a path {#cgp-e044}

```text
[CGP-E044] the type `<Name>` in a wiring path is not declared
```

In a path such as `@app.Greeter`, a lowercase name is a plain label, and any other name has to be a
type. Declare or import the type, or write the name in lowercase.

## Extensible data

The headlines of these two codes state the cause, like `[CGP-E001]`. See [Extensible
data](/docs/reference/errors#extensible-data).

### CGP-E050: operation on a record or an enum {#cgp-e050}

```text
[CGP-E050] missing variant `Bar` on `Big`
```

A builder, an extractor, or a cast does not fit the state of its value, or the type lacks a derive.
Look up the cause, which is one of `CGP-E118` to `CGP-E126`, `CGP-E133`, `CGP-E110`, and `CGP-E117`.
With causes of several kinds, the headline says that
`` the trait `<Trait>` is not implemented for `<Type>` ``.

### CGP-E051: builder step that cannot run {#cgp-e051}

```text
[CGP-E051] field `config` of `App` is not set
```

A step from [`#[builder]`](/docs/reference/attributes/builder) or
[`#[cgp_builder]`](/docs/reference/macros/cgp_builder) reads a field that is not built yet, builds
one that exists, or needs wiring that the context lacks. Call the step that builds the field first,
drop the second of two steps for one field, or wire the component.

## Checks and `type` statements

These continue the codes on [tables of a wrong shape](#tables-of-a-wrong-shape).

### CGP-E060: check without parameters {#cgp-e060}

```text
[CGP-E060] the check of `<entry>` on `<Context>` names no parameters, so it checks the component at the unit parameters `()`
```

The component has type parameters, and the entry does not say which types to check. Write the types
that your program uses: `<entry>: Rectangle` in `check_components!`, or `#[check_params(Rectangle)]`
above an entry of `delegate_and_check_components!`. A lifetime is written as `Life<'a>`. See
[Mistakes in a check](/docs/reference/errors#mistakes-in-a-check).

### CGP-E062: check of no component {#cgp-e062}

```text
[CGP-E062] the check of `<type>` on `<Context>` names no component
```

The entry names a provider or some other type. Name the key that `#[cgp_component]` defines, such as
`GreeterComponent`.

### CGP-E063: `type` statement for another name {#cgp-e063}

```text
[CGP-E063] `<Type>` is not the key of an abstract type, but a `type` statement binds one
```

The left side of a [`type` statement](/docs/reference/macros/delegate_components#the-type-statement)
has to be the key of an abstract type, and another type of that name is in scope. An example is
`std::fmt::Error` for `type Error = AppError;`. Import the key that the `help` names, or write its
path, as `type error_type_provider::Error = AppError;`. Two other forms say that the name
`` is the component of `<Consumer>`, which is not an abstract type ``, which needs an entry with
`:`, or that it `` is a trait ``.

## Headers, getters, builders, and module types

### CGP-E070: header with another key {#cgp-e070}

```text
[CGP-E070] the header derives the component `<Derived>` from the trait name `<Written>`, but the component of `<ProviderTrait>` is `<Component>`
```

The macro adds `Component` to the trait's name in the header, and the real key has another name. The
trait may be imported under another name, or the component may set its key with `name:` or give it
parameters. Name the key in the attribute, as `#[cgp_impl(new UnitArea: AreaComponent)]` or
`#[cgp_provider(AreaComponent)]`. A key with parameters takes those of the header, as
`AreaCalculatorComponent<Square>`. Without a `help`, the key has no public path that the tool can
see from the header. Export it, or add the crate that does as a dependency.

### CGP-E071: getter that copies its field {#cgp-e071}

```text
[CGP-E071] the getter `<name>` returns `<T>` by value, and `<T>` is not `Copy`
```

A getter that returns an owned value copies the field, so the type has to be `Copy`. Return a
reference, as `&str` for a `String`, or `Option<&str>` for an `Option<String>`. For a generic type,
the bound `Copy` on the trait works too. See
[`#[cgp_auto_getter]`](/docs/reference/macros/cgp_auto_getter).

### CGP-E072: builder step out of order {#cgp-e072}

```text
[CGP-E072] the builder step `<step>` runs on `<Input>`, the output of `<producer>` in the chain that `#[use_builder]` declares
```

The body of a `#[cgp_builder]` calls a step before the one that it follows in
[`#[use_builder]`](/docs/reference/attributes/use_builder). Call the producer first. For a step that
has already run, the message says that it `` is called again ``. Remove the second call.

### CGP-E073: module type that is not open {#cgp-e073}

```text
[CGP-E073] the module type `<Type>` of `<Trait>` is not open here
```

A definition builds a type of a [`#[cgp_module]`](/docs/reference/macros/cgp_module) or passes its
value as a struct, and a plain import hides what the type is. Import it with
[`open`](/docs/reference/attributes/use_type_open), as `#[use_type(Amounts.{open Amount})]`. See [A
type of a CGP module](/docs/reference/errors#a-type-of-a-cgp-module).

### CGP-E074: module type without its context {#cgp-e074}

```text
[CGP-E074] the context of the module type `<Type>` cannot be inferred
```

Several contexts can share the type, so its name has to say which one is meant. Write
`Amount::<App> { … }` in plain code. In a CGP definition, this is needed only inside the call of
another macro, such as `matches!`, and the context there is `Self`, as in `Slot::<Self>::Empty`.

## Errors and logs in a body

These codes concern the calls that [`#[handle_error]`](/docs/reference/attributes/handle_error) and
[`#[handle_log]`](/docs/reference/attributes/handle_log) rewrite.

### CGP-E080: `?` on another error {#cgp-e080}

```text
[CGP-E080] `?` cannot convert a `<Source>` into the context's abstract `Error`
```

The function returns the context's `Error`, and the `?` is applied to a `Result` with another error,
such as a `ParseIntError`. Raise it, as `.raise_error::<ParseIntError>()?`. For an error that
borrows, write `.raise_error()?`, and declare the source for every lifetime, as
`#[uses(for<'a> CanRaiseErrorWithContext<Misread<'a>>)]`.

### CGP-E081: raised type not named {#cgp-e081}

```text
[CGP-E081] `.raise_error()` raises a source error type that `<function>` does not declare
```

The attribute cannot see which type the call raises. Name the type at the call, as
`.raise_error::<ParseIntError>()`, or in the attribute, as `#[handle_error(ParseIntError)]`.

### CGP-E082: `.wrap_error()` on another error {#cgp-e082}

```text
[CGP-E082] `.wrap_error()` wraps the context's abstract `Error`, but this `Result` holds a `<Source>`
```

`.wrap_error()` adds a message to an error that is the context's already. Use
`.raise_and_wrap_error::<Source>(…)`, which raises the error first.

### CGP-E083: log field of another type {#cgp-e083}

```text
[CGP-E083] the log field `<field>` has the type `<T>`, which is not a `LogValue`
```

A logger cannot record the field as it is. Record it through `Debug`, as `?user`, or through
`Display`, as `%user`. Or implement [`LogValue`](/docs/reference/traits/log_value) for the type. For
an abstract or generic type, add one of these three traits as a bound.

## Steps of the dependency chain

The other codes mark the lines of the tree. These five are steps, which need no fix. Each says what
the line above it asked for.

### CGP-E101: consumer trait {#cgp-e101}

```text
[CGP-E101] consumer trait impl `<Consumer>` for context `<Context>`
```

The context needs this component. For a type without wiring of its own, the line leaves out the word
"context".

### CGP-E102: provider trait {#cgp-e102}

```text
[CGP-E102] provider trait impl `<ProviderTrait>` with context `<Context>` for provider `<Provider>`
```

The wiring names this provider, and the lines below show what it needs. Above a type that is no
provider, the line reads
`` provider trait `<ProviderTrait>` required of provider `<Provider>` with context `<Context>` ``.

### CGP-E103: lookup at a path {#cgp-e103}

```text
[CGP-E103] redirect lookup to `@<path>` in `<Table>`
```

An `open` statement or a namespace sent the lookup to this path. The table is the context, or a
bundle of providers.

### CGP-E104: another trait {#cgp-e104}

```text
[CGP-E104] trait impl `<Trait>` for `<Type>`
```

The step is a trait that is no component, such as a getter. A missing field that an `#[implicit]`
argument copies has two such lines above it, on `ValueGetter` for `CopyField` and on `FieldGetter`
for `UseContext`.

### CGP-E105: variant of an enum {#cgp-e105}

```text
[CGP-E105] the dispatch of `<method>` to the variant `<Variant>`
```

The enum is dispatched on its variants, and the lines below concern this one.

## Where the chain ends

The last line of the tree has the cause, and the `root cause:` line above the tree repeats it.

### CGP-E110: missing field {#cgp-e110}

```text
[CGP-E110] missing field `<field>` on `<Type>`
```

A provider or a getter reads a field that the struct does not have. Add it, or correct its name on
one side. For a struct of another crate, the message can say that the field `` is not available ``.
Hold the value in a struct of your own in that case. See [Unmet
dependencies](/docs/reference/errors#unmet-dependencies).

### CGP-E111: missing derive {#cgp-e111}

```text
[CGP-E111] `HasField` not derived for field `<field>` of `<Type>`
```

The field exists, and providers cannot see it. Add
[`#[derive(HasField)]`](/docs/reference/derives/derive_has_field) to the struct. See [When the
derive is missing entirely](/docs/reference/errors#when-the-derive-is-missing-entirely).

### CGP-E112: field of another type {#cgp-e112}

This line ends the tree of a [`CGP-E004`](#cgp-e004), in the same words. That entry has the fix.

### CGP-E113: missing wiring {#cgp-e113}

```text
[CGP-E113] missing wiring for `<key>` on `<Context>`
```

The context has no provider for the component, or has it where the lookup does not look. Add the
entry that the `help` names. These cases need something else:

- **An abstract type.** The message says that
  `` the abstract type `<Type>` of `<Trait>` is not bound on `<Context>` ``. Write
  `type Scalar = f64;` before the entries of the table. See [When an abstract type is not
  bound](/docs/reference/errors#when-an-abstract-type-is-not-bound).
- **A missing statement.** When the `help` asks for `open` or `namespace`, the context has entries
  that no lookup reaches. Add the statement, and no entry for the key.
- **A path that is too short.** An entry at a path needs one segment for each parameter of the
  component. Compare its path with the one in the message.
- **A path that ends in `Nil`.** It belongs to a variant without fields, and `Nil` comes from
  `cgp::core::field::types`.
- **A component that a macro calls.** `#[handle_error]` and `#[handle_log]` use components that you
  may not know.
  [`RaiseErrorWithoutContext`](/docs/reference/providers/error/raise_error_without_context),
  [`WrapErrorWithoutContext`](/docs/reference/providers/error/wrap_error_without_context), and
  [`LogWithoutContext`](/docs/reference/providers/log/log_without_context) serve those whose names
  contain `WithContext`. [`EnableLog`](/docs/reference/providers/log/enable_log) or
  [`IgnoreLog`](/docs/reference/providers/log/ignore_log) serves the filter of a log level.

See [Missing wiring](/docs/reference/errors#missing-wiring).

### CGP-E114: missing entry in another table {#cgp-e114}

```text
[CGP-E114] missing entry for `<key>` in provider `<Provider>`
```

The context names a table of its own kind, such as a bundle of providers, and that table lacks the
key. Add the entry there. In a pipeline of handlers, the key is often the output of the step before,
which no later step takes. An abstract type reads
`` the abstract type `<Type>` of `<Trait>` is not bound in provider `<Provider>` ``, and needs a
`type` statement in that table.

### CGP-E115: type that is no provider {#cgp-e115}

```text
[CGP-E115] `<Type>` is not a provider of `<ProviderTrait>`
```

An entry names a type that cannot serve the component. Wire a provider of that trait. These cases
have a fix of their own:

| The entry has | Write |
| --- | --- |
| a provider of another component | that component's key |
| a plain type for an abstract type, as `ScalarTypeProviderComponent: f64` | `type Scalar = f64;`, before all entries |
| a general getter or type provider that needs an adapter | the adapter around it, as [`WithProvider<…>`](/docs/reference/providers/with_provider) |
| `UseField` for a getter with several methods | [`UseFields`](/docs/reference/providers/use_fields) |
| `UseDelegate` for a component without `#[derive_delegate]` | an [`open` statement](/docs/reference/macros/delegate_components#choosing-a-provider-per-type-the-open-statement) |
| `UseDispatch` or `UseDyn` | [`#[derive_dispatch]`](/docs/reference/attributes/derive_dispatch) or [`#[derive_dyn]`](/docs/reference/attributes/derive_dyn) on the component |

### CGP-E116: abstract type that differs {#cgp-e116}

This line ends the tree of a [`CGP-E005`](#cgp-e005), in the same words. Where an enum is
dispatched, the owner in the message is the provider of one variant. The first variant decides the
type, so make the others give the same one.

### CGP-E117: ordinary trait bound {#cgp-e117}

```text
[CGP-E117] the trait bound `<Type: Trait>` is not satisfied
```

A provider needs a trait that is no component, such as `Eq`. Implement or derive it for the type, or
choose another type. When the compiler's headline already says this, the tool keeps that headline
without a code. See [When the missing bound is an ordinary Rust
trait](/docs/reference/errors#when-the-missing-bound-is-an-ordinary-rust-trait).

### CGP-E118: field already set {#cgp-e118}

```text
[CGP-E118] field `<field>` of `<Type>` is already set
```

A second `build_field`, a merge, or a builder step sets a field that the builder has. Remove one of
the two.

### CGP-E119: field not set {#cgp-e119}

```text
[CGP-E119] field `<field>` of `<Type>` is not set
```

An operation needs the field, such as `finalize_build`, `take_field`, or a step that reads it. Set
the field first.

### CGP-E120: missing variant {#cgp-e120}

```text
[CGP-E120] missing variant `<Variant>` on `<Type>`
```

A cast goes to an enum without this variant, or a value is built with a name that the enum does not
have. Add the variant, or correct the name.

### CGP-E121: variant not handled {#cgp-e121}

```text
[CGP-E121] variant `<Variant>` of `<Type>` is not extracted
```

A match ends while this variant is left. Handle it.

### CGP-E122: variant of another type {#cgp-e122}

```text
[CGP-E122] variant `<Variant>` on `<Type>` has type `<actual>`, but `<expected>` is required
```

The two enums of a cast have different payloads under one name. Give both the same type.

### CGP-E123: missing data derive {#cgp-e123}

```text
[CGP-E123] `<Type>` does not implement `<Trait>`
```

The operation needs a trait that only a derive can give. Add the derive that the `help` names, or
[`#[derive(CgpData)]`](/docs/reference/derives/derive_cgp_data), which has them all. A type of
another crate cannot get one.

### CGP-E124: variant already handled {#cgp-e124}

```text
[CGP-E124] variant `<Variant>` of `<Type>` is already extracted
```

An earlier step has already extracted this variant. Remove the second step.

### CGP-E125: field that is not optional {#cgp-e125}

```text
[CGP-E125] field `<field>` of `<Type>` is not optional
```

An operation of the optional builder is called on a plain one. Call
[`to_optional`](/docs/reference/traits/optional/to_optional) on the builder first.

### CGP-E126: builder or extractor in the wrong place {#cgp-e126}

```text
[CGP-E126] an extractor of `<Type>` does not implement `<Trait>`
```

The operation is for the whole struct or enum, and it got a builder or an extractor. Call the one
for the partial value, as `downcast_fields` in place of `downcast`, or finish the value first.

### CGP-E127: provider for another type {#cgp-e127}

```text
[CGP-E127] `<Provider>` implements `<ProviderTrait>` only for `<A>`, not `<B>`
```

The type is a provider of the component, but for another context. For a parameter, the message reads
`` only with `<Param> = <A>`, not `<Param> = <B>` ``, as when a step of a pipeline takes a `u64` and
gets a `String`. Wire a provider for these types, or make this one generic. See [When the provider
serves another type](/docs/reference/errors#when-the-provider-serves-another-type).

### CGP-E128: wiring written by hand {#cgp-e128}

```text
[CGP-E128] the wiring of `<Component>` on `<Context>` has no `IsProviderFor` impl
```

The program implements `DelegateComponent` itself, without the second impl that
`delegate_components!` writes beside it. A check passes, and every call fails. Write the entry with
the macro.

### CGP-E129: type parameter without a bound {#cgp-e129}

```text
[CGP-E129] the type parameter `<T>` of `<function>` is not bounded by `<Trait>`
```

A generic function calls a method of a consumer trait on its parameter. Add the bound `<T>: <Trait>`
to the function.

### CGP-E130: payload without the trait {#cgp-e130}

```text
[CGP-E130] the payload `<Payload>` of the variant `<Variant>` does not implement `<Trait>`
```

`#[cgp_auto_dispatch]` calls the trait on the payload of each variant. Implement the trait for the
payload. Put a payload from another crate into a struct of your own, and give a variant without
fields a struct as its payload. See [A variant without a
provider](/docs/reference/errors#a-variant-without-a-provider).

### CGP-E131: field read by value {#cgp-e131}

```text
[CGP-E131] the field `<field>` of `<Type>` is read by value, and `<F>` is not `Copy`
```

An owned [`#[implicit]`](/docs/reference/attributes/implicit) argument copies its field. Borrow the
field, as `name: &str`, or clone it with `#[implicit(CloneField)]`. An argument that reads from
another argument keeps its source, as `#[implicit(CloneField in request)]`.

### CGP-E132: error without an error kind {#cgp-e132}

```text
[CGP-E132] `<E>` has no error kind: it does not implement `core::error::Error`
```

A provider or a function needs the error kind of a type, which every type with `core::error::Error`
has. An error backend needs it to raise a source error. Implement `core::error::Error` for a type of
your own. For another type, wire an entry of its own that formats it through `Debug` or `Display`.

### CGP-E133: field held as optional {#cgp-e133}

```text
[CGP-E133] field `<field>` of `<Type>` is held as optional, but has to be unset
```

An operation of the plain builder is called on an optional one. The message can also say that the
field has to be set. Use only the operations of the optional builder, or call this one before
`to_optional`.

### CGP-E134: abstract type without its bound {#cgp-e134}

This line is the cause behind a [`CGP-E006`](#cgp-e006), in the same words. That entry has the fix.

## Rewrites without a code

The tool also makes some messages easier to read without giving them a code. You can see these
changes under a headline that the compiler wrote:

- **Names of fields, lists, and paths** read as you write them: `Symbol!("name")`, `Product![A, B]`,
  and `Path!(@app.Component)`. A list of named fields reads as a struct, as
  [`Struct! { name: String }`](/docs/reference/macros/struct).
- **Module paths** in front of a type are left out, unless they tell two types apart.
- **A missing field** in a note reads as a missing field, and not as an unmet `HasField`.
- **The notes `required for …`** name the consumer and provider traits in place of the generated
  ones.
- **Suggestions that would not compile** are left out, such as the one to call a method as an
  associated function.
- **A misspelled import** in `#[use_type]` gets a `help` that corrects the import too.

---

*This page was written by an AI agent from the CGP knowledge base. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
