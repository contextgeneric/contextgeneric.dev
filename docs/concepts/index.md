---
title: 'The ideas behind pluggable implementations'
sidebar_label: 'Overview'
sidebar_position: 0
description: 'Why Context-Generic Programming works the way it does: one page for each idea, from Rust coherence rules to builders, modules, and type-level languages.'
---

# Concepts

These pages explain why [Context-Generic Programming (CGP)](/docs/) works as it does. Each one
explains a single idea, and starts from a concrete case. You can read them without running anything,
and need to know only Rust's traits and generics.

To write a program first, start with the [tutorials](/docs/tutorials/hello). The
[reference](/docs/reference/) has the exact form of each construct.

## Where to start

- **The reason for CGP:** [Bypassing coherence](./core-ideas/coherence.md) explains why Rust allows
  one implementation for each type, and how several can exist side by side.
- **The route of a call to its code:** [Consumer and provider
  traits](./core-ideas/consumer-and-provider-traits.md) follows a method call through the wiring.
- **The amount of CGP that a program needs:** [Modularity
  Hierarchy](./choosing-implementations/modularity-hierarchy.md) compares CGP with plain traits,
  enums, and trait objects, and lists its costs.

## Core ideas

- [Bypassing coherence](./core-ideas/coherence.md): two implementations that Rust refuses, and a
  name for each.
- [Consumer and provider traits](./core-ideas/consumer-and-provider-traits.md): one trait for
  callers, and one for implementations.
- [Impl-side dependencies](./core-ideas/impl-side-dependencies.md): needs of an implementation that
  its callers do not see.
- [Implicit arguments](./core-ideas/implicit-arguments.md): arguments that come from the fields of a
  context.
- [Abstract types](./core-ideas/abstract-types.md): a type that the context chooses once for all its
  code.
- [Checking your wiring](./core-ideas/check-traits.md): how to find a mistake beside the table that
  has it.

## Choosing implementations

- [Modularity Hierarchy](./choosing-implementations/modularity-hierarchy.md): how much choice a
  program needs.
- [Higher-order providers](./choosing-implementations/higher-order-providers.md): an implementation
  that leaves a part of its work to another.
- [Choosing a provider at runtime](./choosing-implementations/runtime-choice.md): a choice by a
  configuration file or a test.
- [Dispatching on enum variants](./choosing-implementations/dispatching.md): separate code for each
  variant.

## Sharing wiring

- [Aggregate providers](./sharing-wiring/aggregate-providers.md): a group of choices under one name.
- [Namespaces](./sharing-wiring/namespaces.md): a table that many contexts join.
- [Type-level tables](./sharing-wiring/type-level-tables.md): how a Rust trait works as a table,
  without CGP.

## Application code

- [Modular error handling](./application-code/modular-error-handling.md): functions that fail
  without naming an error type.
- [Modular logging](./application-code/modular-logging.md): functions that log without naming a
  library.
- [CGP modules](./application-code/cgp-modules.md): functions that share structs, whose field types
  the context chooses.
- [Application builders](./application-code/application-builders.md): an application from one
  function for each field.
- [Recovering `Send` bounds](./application-code/send-bounds.md): async methods in tasks that move
  between threads.

## Generic data and computation

- [Extensible records](./generic-data/extensible-records.md): code that works with the fields of any
  struct.
- [Extensible variants](./generic-data/extensible-variants.md): code that works with the variants of
  any enum.
- [Handlers](./generic-data/handlers.md): steps of a computation that an application chains.
- [Monadic handlers](./generic-data/monadic-handlers.md): chains that decide after each step whether
  to go on.
- [Type-level DSLs](./generic-data/type-level-dsls.md): small languages whose programs are Rust
  types.

The [glossary](/docs/reference/glossary) explains each term that these pages use.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
