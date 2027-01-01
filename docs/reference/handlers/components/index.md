---
title: 'Handler components and macros'
sidebar_label: 'Overview'
sidebar_position: 0
description: 'The handler components of CGP, which compute an output from an input, synchronous or async and fallible or not, and the macros that write a provider for them.'
---

# Handler components and macros

The handler components of [Context-Generic Programming (CGP)](/docs/) compute an output from an
input. They differ in whether the computation is async, can fail, and takes its input by reference.

## The constructs

- [`Computer`](./computer.md)
- [`TryComputer`](./try_computer.md)
- [`Handler`](./handler.md)
- [`Producer`](./producer.md)
- [`AsyncComputer`](./async_computer.md)
- [`ComputerRef`](./computer_ref.md)
- [`TryComputerRef`](./try_computer_ref.md)
- [`HandlerRef`](./handler_ref.md)
- [`AsyncComputerRef`](./async_computer_ref.md)
- [`#[cgp_computer]`](./cgp_computer.md)
- [`#[cgp_producer]`](./cgp_producer.md)
- [`CanRun`](./runner.md)
- [`CanSendRun`](./send_runner.md)
- [`HasRuntime`](./has_runtime.md)
- [`HasRuntimeType`](./has_runtime_type.md)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
