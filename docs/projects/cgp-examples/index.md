---
sidebar_label: 'Overview'
sidebar_position: 0
description: 'Nine small demonstration crates built with CGP, such as a notifier chosen by a configuration file, a payment import, and an extensible interpreter.'
---

# cgp-examples

`cgp-examples` is a repository of nine small programs built with [Context-Generic
Programming](/docs/) (CGP), a language extension for Rust with pluggable trait implementations at
compile-time. Each crate shows one area of CGP working in code, and between them they cover a wide
range of CGP's design patterns. They share a workspace and nothing else, so you can read them in any
order.

The crates are demonstrations, not libraries. None is published, and nobody adds them as a
dependency: the way to use one is to clone the repository and run it, or read it. The code these pages
show uses current CGP idioms throughout, so it is safe to copy for the patterns it shows.

## The crates

| Crate | What it shows | How it runs |
|---|---|---|
| [`notifier`](./notifier.md) | a notifier that a configuration file chooses, or that an application fixes when it is built: a provider chosen at runtime | five tests |
| [`payment-import`](./payment-import.md) | a nightly import whose errors and log lines name the batch, which the application adds: details from the context | six tests, one of which reads the log of `tracing` |
| [`expression`](./expression/index.md) | an arithmetic interpreter that gains operators and operations without editing old code: the extensible visitor pattern | three unit tests, and a test to add for each of the other contexts |
| [`web-app`](./web-app/index.md) | one social-media backend wired four ways, from one trait per domain to namespace defaults | a check of its wiring; every provider body is `todo!()` |
| `area` | the area of several shapes, from one function over a shape's fields to a component whose providers compose | tests of each step |
| `shapes` | operations over an enum of shapes, each sent to the implementation of its variant without a `match` | tests of each operation |
| `builder` | an application assembled from per-subsystem builders that never name the struct they build: the extensible builder pattern | compile-time checks of its builders |
| `transfer` | a balance-and-transfer HTTP service whose every domain type and operation is a component, organized with a namespace | a server binary |
| `greet` | a greeting written as a CGP function, as a component with two providers, and over an abstract type | three binaries |

The pages for `builder`, `transfer`, and `greet` are still being written. Each of these crates is in
its own directory of the repository, and `transfer` has a README of its own. `area` and `shapes`
have no page here. The tutorial [Area calculation](/docs/tutorials/area-calculation) teaches the
program of `area`, and [Dispatching on enum variants](/docs/concepts/dispatching) explains the idea
of `shapes`.

## Where to start

- **To see errors, logs, and a configuration file** in a program, start with
  [`notifier`](./notifier.md) and [`payment-import`](./payment-import.md).
- **To see the extensible visitor pattern**, start with [`expression`](./expression/index.md), whose
  four examples build on each other.
- **To see how wiring changes as an application grows**, read the four stages of
  [`web-app`](./web-app/index.md) in order.
- **To learn CGP from the beginning**, start with the [Hello World tutorial](/docs/tutorials/hello)
  instead; these pages assume it rather than teach it.

## Running the crates

Clone the [repository](https://github.com/contextgeneric/cgp-examples) and work from its root. The
workspace builds on stable Rust 1.90 or later, with the 2024 edition, and each crate is a package of
its own, such as `cgp-example-expression`, so `cargo test -p cgp-example-expression` runs one
crate's tests. Each crate's pages give the command for its programs.

## Where to go next

- [`notifier`](./notifier.md): a provider that a configuration file chooses.
- [`payment-import`](./payment-import.md): errors and log lines with a value of the application.
- [`expression`](./expression/index.md): the extensible visitor pattern, in four contexts.
- [`web-app`](./web-app/index.md): one application's wiring at four scales.
- [Projects](../index.md): the other projects on this site, and a table from each CGP pattern to an
  example that shows it.
- [Extensible data types, part 1](/blog/extensible-datatypes-part-1) and
  [part 2](/blog/extensible-datatypes-part-2): the posts that developed the `builder` and
  `expression` crates. Their code predates the current design.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the project's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
