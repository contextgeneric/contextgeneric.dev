---
title: 'Reference of all constructs'
sidebar_label: 'Overview'
sidebar_position: 0
description: 'Find a CGP macro, attribute, trait, or provider: the constructs to learn first, a group of pages for each task, and a table of the smaller names.'
---

# Reference

Each construct of [Context-Generic Programming (CGP)](/docs/) has a page here, with an example,
every form that it accepts, and the code that it generates. Related constructs stand in one group.
The first page of a group shows them in one program, and says which one to choose.

To learn CGP from the start, begin with the [Hello World tutorial](/docs/tutorials/hello). The
[concepts](/docs/concepts/) explain why CGP works as it does.

## The constructs to learn first

Many programs need only these. The first three write a function that reads its values from a struct:

| Construct | What it does |
| --- | --- |
| [`#[cgp_fn]`](./functions/cgp_fn.md) | Turns a function into a method of every type that has what it needs |
| [`#[implicit]`](./fields/implicit.md) | Reads an argument of the function from a field |
| [`#[derive(HasField)]`](./fields/derive_has_field.md) | Makes the fields of a struct available |

The other four give a trait several implementations, and let each type choose one:

| Construct | What it does |
| --- | --- |
| [`#[cgp_component]`](./components/cgp_component.md) | Turns a trait into a component, which can have several implementations |
| [`#[cgp_impl]`](./components/cgp_impl.md) | Writes one of the implementations, called a provider |
| [`delegate_components!`](./wiring/delegate_components.md) | Chooses the provider for a type |
| [`check_components!`](./checking/check_components.md) | Checks that the type has what the provider needs |

## Groups by task

The groups stand here in the order of the sidebar:

| You want to | Group |
| --- | --- |
| Write several implementations of a trait, and let each type choose one | [Components and providers](./components/index.md) |
| Write one implementation for every type that has what it needs | [Functions and modules](./functions/index.md) |
| State what an implementation needs, and what its trait promises to callers | [Dependencies](./dependencies/index.md) |
| Read a field of a type that the code does not know | [Fields](./fields/index.md) |
| Name a type, such as a number type, that each program chooses | [Abstract types](./abstract-types/index.md) |
| Choose the providers of a type in a table | [Wiring](./wiring/index.md) |
| Find a missing field or trait beside the table, and not at a distant call | [Checking](./checking/index.md) |
| Choose an implementation from a configuration file or in a test | [Runtime choice](./runtime-choice/index.md) |
| Send an enum to the implementation for its current variant | [Enum dispatch](./enum-dispatch/index.md) |
| Shorten a long table, or share it between applications | [Namespaces](./namespaces/index.md) |
| Raise errors and add messages, with `anyhow` or an error type of your own | [Error handling](./error-handling/index.md) |
| Log through `tracing` or another library | [Logging](./logging/index.md) |
| Chain the steps of a computation, and replace one of them | [Handlers](./handlers/index.md) |
| Build and read structs and enums by the names of their fields and variants | [Extensible data](./extensible-data/index.md) |
| Understand a type such as `Symbol<4, Chars<..>>` in an error | [Type-level names and lists](./type-level/index.md) |

Three more pages concern all groups:

- **[Crates, features, and imports](./crates-and-features.md)** says what to add to `Cargo.toml`,
  and which module has a name that is not in the prelude.
- **[Compile errors](./errors.md)** leads from a message of the compiler to the mistake behind it.
- **[The glossary](./glossary.md)** defines the terms of this documentation.

## Looking for a name you don't see?

Each construct stands on the page of its group. The names below have no page of their own, and are
explained on the pages beside them.

### In your code

| Name | Page |
| --- | --- |
| `#[cgp_new_provider]` | [`#[cgp_provider]`](./components/cgp_provider.md) |
| `open`, `type`, and `namespace` in a table, and the operators `->` and `=>` | [`delegate_components!`](./wiring/delegate_components.md) |
| `#[check_trait]`, `#[check_providers]` | [`check_components!`](./checking/check_components.md) |
| `#[check_params]`, `#[skip_check]` | [`delegate_and_check_components!`](./checking/delegate_and_check_components.md) |
| `#[dispatch]` | [`#[derive_dispatch]`](./enum-dispatch/derive_dispatch.md) |
| `raise_error!`, `.raise_error()`, `.wrap_error(..)`, `.raise_and_wrap_error(..)` | [`#[handle_error]`](./error-handling/handle_error.md) |
| `log_trace!`, `log_debug!`, `log_info!`, `log_warn!`, `log_error!`, `log_any_level!` | [`#[handle_log]`](./logging/handle_log.md) |
| `AnyLogLevel`, `LevelTrace`, `LevelDebug`, `LevelInfo`, `LevelWarn`, `LevelError` | [Log levels](./logging/log_levels.md) |
| `LogPrimitive`, `LogAny`, `LogDisplay`, `LogDebug`, `LogOption` | [`LogValue`](./logging/log_value.md) |
| `LogSite`, `LogFields` | [`LogEvent`](./logging/log_event.md) |
| `ErrorOf`, `ErrorOnly` | [`HasErrorType`](./error-handling/has_error_type.md) |
| `IntoDisplayString` | [`DisplayError`](./error-handling/display_error.md) |
| `TypeOf` | [`HasType`](./abstract-types/has_type.md) |
| `RuntimeOf` | [`HasRuntimeType`](./handlers/components/has_runtime_type.md) |
| `NoCode` | [Handler components](./handlers/components/index.md#several-computations) |
| `MissingField` | [`FinalizeOptional`](./extensible-data/optional-fields/finalize_optional.md) |
| `product!` | [`Product!`](./type-level/product.md) |

### Consumer and provider traits

A component has a trait for callers and one for providers, and its page is named after one of the
two. This table leads from the other name to the page:

| Name | Page |
| --- | --- |
| `ErrorRaiser`, `ErrorRaiserWithContext` | [`CanRaiseError`](./error-handling/can_raise_error.md), [`CanRaiseErrorWithContext`](./error-handling/can_raise_error_with_context.md) |
| `ErrorWrapper`, `ErrorWrapperWithContext` | [`CanWrapError`](./error-handling/can_wrap_error.md), [`CanWrapErrorWithContext`](./error-handling/can_wrap_error_with_context.md) |
| `Logger`, `LoggerWithContext` | [`CanLog`](./logging/can_log.md), [`CanLogWithContext`](./logging/can_log_with_context.md) |
| `LogFilter`, `CommonLogFieldsGetter` | [`CanFilterLog`](./logging/can_filter_log.md), [`HasCommonLogFields`](./logging/has_common_log_fields.md) |
| `TypeProvider` | [`HasType`](./abstract-types/has_type.md) |
| `Runner`, `SendRunner` | [`CanRun`](./handlers/components/runner.md), [`CanSendRun`](./handlers/components/send_runner.md) |
| `CanCompute`, `CanComputeRef` | [`Computer`](./handlers/components/computer.md), [`ComputerRef`](./handlers/components/computer_ref.md) |
| `CanComputeAsync`, `CanComputeAsyncRef` | [`AsyncComputer`](./handlers/components/async_computer.md), [`AsyncComputerRef`](./handlers/components/async_computer_ref.md) |
| `CanTryCompute`, `CanTryComputeRef` | [`TryComputer`](./handlers/components/try_computer.md), [`TryComputerRef`](./handlers/components/try_computer_ref.md) |
| `CanHandle`, `CanHandleRef` | [`Handler`](./handlers/components/handler.md), [`HandlerRef`](./handlers/components/handler_ref.md) |
| `CanProduce` | [`Producer`](./handlers/components/producer.md) |

The key of a component is the name of its provider trait with `Component` behind it, such as
`ErrorRaiserComponent`. The page of [`#[cgp_component]`](./components/cgp_component.md) explains it.

### Variants of a combinator

| Name | Page |
| --- | --- |
| `MatchWithHandlersRef`, `MatchWithHandlersMut`, `DispatchMatchers` | [`MatchWithHandlers`](./handlers/dispatch/match_with_handlers.md) |
| `MatchWithValueHandlersRef`, `MatchWithValueHandlersMut` | [`MatchWithValueHandlers`](./handlers/dispatch/match_with_value_handlers.md) |
| `MatchWithFieldHandlersRef` | [`MatchWithFieldHandlers`](./handlers/dispatch/match_with_field_handlers.md) |
| `MatchFirstWithHandlersRef`, `MatchFirstWithHandlersMut` | [`MatchFirstWithHandlers`](./handlers/dispatch/match_first_with_handlers.md) |
| `MatchFirstWithValueHandlers`, `MatchFirstWithFieldHandlers`, and both with `Ref` or `Mut` | [`MatchFirstWithHandlers`](./handlers/dispatch/match_first_with_handlers.md) |
| `ExtractFirstFieldAndHandle` | [`ExtractFieldAndHandle`](./handlers/dispatch/extract_field_and_handle.md) |
| `HandleFirstFieldValue` | [`HandleFieldValue`](./handlers/dispatch/handle_field_value.md) |
| `IdentMonadic`, `AndThenMonadic`, `OrElseMonadic`, `AndThenMonadicTrans`, `OrElseMonadicTrans` | [Monads](./handlers/monads/index.md#the-monad-markers) |
| `TryPromoteProviders` | [`PipeMonadic`](./handlers/monads/pipe_monadic.md) |

### In expansions and errors

| Name | Page |
| --- | --- |
| `Symbol<..>`, the type behind `Symbol!` | [`Symbol!`](./type-level/symbol.md) and [`Chars`](./type-level/chars.md) |
| `IsPresent`, `IsNothing`, `IsVoid`, `IsOptional` | [`MapType`](./extensible-data/maps/map_type.md) |
| `IsRef`, `IsMut` | [`MapTypeRef`](./extensible-data/maps/map_type_ref.md) |
| `__Partial{Name}` | [`#[derive(BuildField)]`](./extensible-data/shapes/derive_build_field.md), [`#[derive(ExtractField)]`](./extensible-data/shapes/derive_extract_field.md) |
| `__PartialRef{Name}` | [`#[derive(ExtractField)]`](./extensible-data/shapes/derive_extract_field.md) |
| `FieldsBuilder`, `FieldsExtractor` | [`CanBuildFrom`](./extensible-data/casts/can_build_from.md), [`CanUpcast`](./extensible-data/casts/can_upcast.md) |
| `IsFieldBuilderStep`, `IsRecordBuilderStep` | [`#[builder]`](./extensible-data/builder-functions/builder.md) |
| `IsCompositeBuilderStep` | [`#[cgp_builder]`](./extensible-data/builder-functions/cgp_builder.md) |
| `HasFieldHandlers`, `ToFieldHandlers`, `MapFieldHandler`, `MapExtractFieldAndHandle`, `MapExtractFirstFieldAndHandle` | [`MatchWithFieldHandlers`](./handlers/dispatch/match_with_field_handlers.md) |
| `ToBuildAndMergeHandler` | [`BuildAndMergeOutputs`](./handlers/dispatch/build_and_merge_outputs.md) |
| `IsImplemented`, `IsUnimplemented` | [`ErrorImplKind`](./error-handling/error_impl_kind.md), [`DisplayImplKind`](./error-handling/display_impl_kind.md) |
| `TypeKey` | [`IsTypeComponent`](./abstract-types/is_type_component.md) |
| `copy_value` | [`#[cgp_auto_getter]`](./fields/cgp_auto_getter.md) |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
