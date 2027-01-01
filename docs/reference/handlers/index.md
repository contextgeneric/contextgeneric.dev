---
title: 'Handlers'
sidebar_label: 'Overview'
sidebar_position: 0
description: 'The CGP constructs for computations with a common interface, which a context can chain, adapt, and dispatch in its wiring.'
---

# Handlers

These constructs of [Context-Generic Programming (CGP)](/docs/) give computations a common interface,
so that a context can chain and replace them in its wiring.

## The constructs

| Part | Constructs |
| --- | --- |
| [Components and macros](./components/index.md) | [`Computer`](./components/computer.md), [`TryComputer`](./components/try_computer.md), [`Handler`](./components/handler.md), [`Producer`](./components/producer.md), [`AsyncComputer`](./components/async_computer.md), [`ComputerRef`](./components/computer_ref.md), [`TryComputerRef`](./components/try_computer_ref.md), [`HandlerRef`](./components/handler_ref.md), [`AsyncComputerRef`](./components/async_computer_ref.md), [`#[cgp_computer]`](./components/cgp_computer.md), [`#[cgp_producer]`](./components/cgp_producer.md), [`CanRun`](./components/runner.md), [`CanSendRun`](./components/send_runner.md), [`HasRuntime`](./components/has_runtime.md), [`HasRuntimeType`](./components/has_runtime_type.md) |
| [Combinators](./combinators/index.md) | [`PipeHandlers`](./combinators/pipe_handlers.md), [`ComposeHandlers`](./combinators/compose_handlers.md), [`ReturnInput`](./combinators/return_input.md), [`Promote`](./combinators/promote.md), [`PromoteAsync`](./combinators/promote_async.md), [`PromoteRef`](./combinators/promote_ref.md), [`TryPromote`](./combinators/try_promote.md), [`PromoteComputer`](./combinators/promote_computer.md), [`PromoteTryComputer`](./combinators/promote_try_computer.md), [`PromoteProducer`](./combinators/promote_producer.md), [`PromoteAsyncComputer`](./combinators/promote_async_computer.md), [`PromoteHandler`](./combinators/promote_handler.md), [`UseInputDelegate`](./combinators/use_input_delegate.md) |
| [Dispatch combinators](./dispatch/index.md) | [`MatchWithHandlers`](./dispatch/match_with_handlers.md), [`MatchFirstWithHandlers`](./dispatch/match_first_with_handlers.md), [`MatchWithValueHandlers`](./dispatch/match_with_value_handlers.md), [`MatchWithFieldHandlers`](./dispatch/match_with_field_handlers.md), [`ExtractFieldAndHandle`](./dispatch/extract_field_and_handle.md), [`HandleFieldValue`](./dispatch/handle_field_value.md), [`DowncastAndHandle`](./dispatch/downcast_and_handle.md), [`BuildWithHandlers`](./dispatch/build_with_handlers.md), [`BuildAndSetField`](./dispatch/build_and_set_field.md), [`BuildAndMerge`](./dispatch/build_and_merge.md), [`BuildAndMergeOutputs`](./dispatch/build_and_merge_outputs.md) |
| [Monads](./monads/index.md) | [`PipeMonadic`](./monads/pipe_monadic.md), [`BindOk`](./monads/bind_ok.md), [`BindErr`](./monads/bind_err.md), [`MonadicBind`](./monads/monadic_bind.md), [`ContainsValue`](./monads/contains_value.md), [`LiftValue`](./monads/lift_value.md), [`MonadicTrans`](./monads/monadic_trans.md) |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
