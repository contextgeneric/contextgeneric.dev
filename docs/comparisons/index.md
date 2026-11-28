---
sidebar_label: 'Overview'
sidebar_position: 0
description: 'Compare Context-Generic Programming with familiar programming models through vocabulary, examples, trade-offs, and limits.'
---

# Comparisons

These pages place [Context-Generic Programming](/docs/) beside the ideas you may already know:
dependency injection, type classes, effect handlers, dynamic dispatch, and other approaches to
reusable implementations. CGP extends Rust with pluggable trait implementations, chosen per context
and resolved at compile time, and each comparison maps one familiar model onto that machinery, then
marks where the correspondence stops.

CGP is a library on stable Rust, and a consumer trait is an ordinary Rust trait. Every page states
that frame, because the comparison is about where the ideas meet rather than about abandoning the
other tool.

## Which page to read

Choose the page that matches your background. Rust's own proposals come first, followed by
type-system concepts, dependency injection, and runtime or security mechanisms, and then C++
policy-based design and the comparison of trait systems without coherence.

| If you know | Read |
| --- | --- |
| Rust's coherence debates: specialization, named impls, contexts and capabilities | [Rust's own proposals](./rust-language-proposals.md) |
| Haskell, Agda, or Lean type classes | [Type classes](./type-classes.md) |
| OCaml or Standard ML signatures, structures, and functors | [ML modules](./ml-modules.md) |
| Scala `given`/`using`, Haskell `ImplicitParams`, or the `Reader` monad | [Implicit parameters](./implicit-parameters.md) |
| Koka, OCaml 5, Flix, or Eff effect handlers | [Algebraic effects](./algebraic-effects.md) |
| PureScript rows, OCaml polymorphic variants, or structural typing | [Row polymorphism](./row-polymorphism.md) |
| Spring, Guice, Dagger, or constructor injection | [Dependency injection](./dependency-injection.md) |
| JavaScript, Python, Smalltalk, C++ or Java virtual methods, Go interfaces, vtables, prototypes, or multiple dispatch | [Dynamic dispatch](./dynamic-dispatch.md) |
| Bevy reflection, Zig `comptime`, or Rust's reflection work | [Reflection](./reflection.md) |
| Object capabilities, `cap-std`, WASI, Effekt, or Scala capture checking | [Capabilities](./capabilities.md) |
| C++ templates, policy classes, CRTP, and concepts | [Policy-based design](./policy-based-design.md) |
| Cairo's named impls, or how Scala, OCaml, and Haskell choose among overlapping impls | [Traits without coherence](./traits-without-coherence.md) |

## What every page shares

Each page begins with a vocabulary map and a brief account of the related idea. It then shows
how CGP expresses comparable behavior, identifies the context and target in its examples, and
explains where the analogy stops. Separate sections cover costs, cases favoring the other tool,
and behavior that may differ from your expectations.

Each comparison cites its sources and records how its examples were checked. The Sources section
distinguishes compiled snippets from examples checked against documentation or taken from a
proposal. CGP examples have compiled counterparts in the website's verification suite.

## Where to go next

The [Concepts](/docs/concepts/) pages explain CGP's own ideas without reference to another paradigm,
and each comparison links the concept pages it rests on. The [tutorials](/docs/tutorials/hello) build
working programs, and the [reference](/docs/reference/) specifies each construct a comparison names.
The [glossary](/docs/reference/glossary) defines the terms used across all of them, CGP's own and the
borrowed ones alike.

---

*This page was written by an AI agent from the CGP knowledge base. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*