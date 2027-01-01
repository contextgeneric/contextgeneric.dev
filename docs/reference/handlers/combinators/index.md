---
title: 'Handler combinators'
sidebar_label: 'Overview'
sidebar_position: 0
description: 'The CGP providers that build a handler from others: chaining a list of handlers, returning the input, and adapting one kind of handler to another.'
---

# Handler combinators

These providers of [Context-Generic Programming (CGP)](/docs/) build a handler from others, or adapt
one kind of handler to another.

## The constructs

- [`PipeHandlers`](./pipe_handlers.md)
- [`ComposeHandlers`](./compose_handlers.md)
- [`ReturnInput`](./return_input.md)
- [`Promote`](./promote.md)
- [`PromoteAsync`](./promote_async.md)
- [`PromoteRef`](./promote_ref.md)
- [`TryPromote`](./try_promote.md)
- [`PromoteComputer`](./promote_computer.md)
- [`PromoteTryComputer`](./promote_try_computer.md)
- [`PromoteProducer`](./promote_producer.md)
- [`PromoteAsyncComputer`](./promote_async_computer.md)
- [`PromoteHandler`](./promote_handler.md)
- [`UseInputDelegate`](./use_input_delegate.md)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
