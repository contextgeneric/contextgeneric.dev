---
title: 'CGP concepts, explained with their costs'
sidebar_label: 'Overview'
sidebar_position: 0
description: 'The concept pages of Context-Generic Programming: coherence, the consumer and provider split, dependencies, composition, and the applied designs, each with its cost.'
---

# Concepts

[Context-Generic Programming](/docs/) (CGP) extends Rust with pluggable trait implementations,
connecting reusable implementations to the types that use them through compile-time wiring.
Understanding that connection explains how providers obtain dependencies, how contexts choose shared
types and values, and how implementations compose into larger operations. These pages develop those
ideas alongside their costs. You can read them without running code, and familiarity with Rust
traits and generic bounds is enough to start.

If you want to learn by building a program, the [tutorials](/docs/tutorials/hello) introduce the
same ideas through working code. Once you need the syntax or precise behavior of a construct, the
[reference](/docs/reference/) supplies that detail.

## Where to start

Choose an entry point for the question you want answered:

- **Why does CGP exist?** [Bypassing coherence](./core-ideas/coherence.md) explains how Rust keeps trait
  implementations unambiguous and how CGP allows reusable alternatives within those rules.
- **How does CGP work?** [Consumer and provider traits](./core-ideas/consumer-and-provider-traits.md) explains
  the split between the trait callers use and the trait providers implement, then traces a method call.
- **Should I use CGP?** [Modularity Hierarchy](./choosing-implementations/modularity-hierarchy.md) compares ordinary traits,
  blanket implementations, and wired components so you can choose what your problem requires.

If you would like more background on traits or generic bounds first, the
[tutorials](/docs/tutorials/hello) show them in working programs, and these explanations will still
be here when you return.

## The concepts by topic

The sidebar groups the pages by what you may want to understand, from the trait model to its
applications. The lists below say what each page covers, so you can also follow a particular
question across the section.

### Traits and implementation choices

The trait pages begin with Rust's rules for choosing implementations, then explain how CGP builds
on them and where that additional structure is useful:

- [Bypassing coherence](./core-ideas/coherence.md): Why Rust restricts overlapping implementations and how
  separate provider types let alternative implementations coexist.
- [Consumer and provider traits](./core-ideas/consumer-and-provider-traits.md): How the trait split and wiring
  connect a method call to a provider.
- [Type-level tables](./sharing-wiring/type-level-tables.md): How a trait with an associated type works as a
  compile-time map, in plain Rust.
- [Modularity Hierarchy](./choosing-implementations/modularity-hierarchy.md): How to choose how much of CGP a program needs.

### Dependencies

Once a caller depends on a consumer trait, the chosen provider can have further requirements of
its own. The dependency pages explain how those requirements reach the context as traits, values,
and types:

- [Impl-side dependencies](./core-ideas/impl-side-dependencies.md): Traits, values, and types required by an
  implementation without appearing in its public interface.
- [Implicit arguments](./core-ideas/implicit-arguments.md): Values read from context fields.
- [Abstract types](./core-ideas/abstract-types.md): Types selected by a context and shared by generic code.

### Composition and wiring

As implementations grow, wiring needs to express their relationships and remain practical to
maintain. These pages explain composition, shared tables, and checks on the resulting choices:

- [Checking your wiring](./core-ideas/check-traits.md): Why wiring errors can remain undetected until use, and
  how compile-time checks report missing requirements near the wiring.
- [Higher-order providers](./choosing-implementations/higher-order-providers.md): Providers that take other providers as parameters.
- [Choosing a provider at runtime](./choosing-implementations/runtime-choice.md): A provider that a
  configuration file or a test picks.
- [Aggregate providers](./sharing-wiring/aggregate-providers.md): Groups of provider choices reused across contexts.
- [Namespaces](./sharing-wiring/namespaces.md): Shared wiring organized by paths and inherited by contexts.

### Applications of the design

The same separation between interfaces, providers, and wiring supports more specialized designs.
These pages follow it into errors, computations, and generic operations on data:

- [Modular error handling](./application-code/modular-error-handling.md): Choosing an error type and the providers
  that construct errors and attach detail.
- [Modular logging](./application-code/modular-logging.md): Functions that log without naming a
  library.
- [CGP modules](./application-code/cgp-modules.md): Functions that share structs whose field types
  the context chooses.
- [Application builders](./application-code/application-builders.md): An application built from one
  function for each field.
- [Handlers](./generic-data/handlers.md): Computations represented as composable components.
- [Monadic handlers](./generic-data/monadic-handlers.md): Composing computations through a monad.
- [Extensible records](./generic-data/extensible-records.md): Generic operations over struct fields.
- [Extensible variants](./generic-data/extensible-variants.md): Generic operations over enum variants.
- [Dispatching](./choosing-implementations/dispatching.md): Routing variants to their handlers.
- [Type-level DSLs](./generic-data/type-level-dsls.md): Representing a small language as types resolved by the compiler.
- [Recovering `Send` bounds](./application-code/send-bounds.md): Requiring sendable futures when spawning async CGP tasks.

If you came here because a page used a term you did not recognize, the
[glossary](/docs/reference/glossary) defines the vocabulary used across this documentation and points
at the page that explains each term.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
