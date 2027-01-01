---
sidebar_label: 'Overview'
sidebar_position: 0
description: 'The complete reference for every CGP construct, grouped by job, with the constructs a newcomer needs first and a lookup table for names without a page.'
---

# Reference

This is the complete reference for every construct of [Context-Generic Programming (CGP)](/docs/):
what each one is for, when to reach for it, how to write it, and what it generates. It is the place
to look when you already know the name of the thing you need.

If you are still learning CGP, the [tutorials](/docs/tutorials/hello) are the better starting point.
This section assumes you know what a component and a provider are, and it explains constructs one at a
time rather than building an idea up. When a page here tells you *what* a construct does and you want
to know *why* CGP works that way, the [concepts](/docs/concepts/) are where each idea is explained on
its own.

## The core constructs

Most CGP code uses a small number of constructs over and over. If you read nothing else here, read
these.

| Construct | What it does |
|---|---|
| [`#[cgp_component]`](./components/cgp_component.md) | Turns a trait into a component that can have many implementations |
| [`#[cgp_impl]`](./components/cgp_impl.md) | Writes one of those implementations |
| [`delegate_components!`](./wiring/delegate_components.md) | Chooses which implementation a given type uses |
| [`check_components!`](./checking/check_components.md) | Verifies that choice at compile time |
| [`#[cgp_fn]`](./functions/cgp_fn.md) | Defines a trait that only ever needs one implementation |
| [`#[implicit]`](./fields/implicit.md) | Reads a value out of the context as if it were a function argument |

The first four are the full component cycle: define, implement, wire, verify. The last two are how
most code avoids needing that cycle at all. Reach for them first, and climb to a full component when
a trait needs a second implementation.

## Constructs by task

The rest of the reference is grouped by the job a construct does rather than by what kind of thing
it is. The sidebar groups the pages in the same way, and each group opens with a list of its
constructs.

### Define and implement a trait

[`#[cgp_component]`](./components/cgp_component.md) is the foundational macro, turning one trait into
the consumer trait callers use and the provider trait implementations target. A provider is then
written with [`#[cgp_impl]`](./components/cgp_impl.md), which keeps `self` and the consumer method
signatures; [`#[cgp_provider]`](./components/cgp_provider.md) is the lower-level form underneath it,
which you will read in generated code more often than you write. When a trait needs only one
implementation and does not need wiring, [`#[cgp_fn]`](./functions/cgp_fn.md) builds it straight from a
function, and [`#[blanket_trait]`](./functions/blanket_trait.md) does the same from a trait with
default methods. [`#[async_trait]`](./components/async_trait.md) is how a CGP trait declares an
`async fn`.

### Wire a type to its implementations

[`delegate_components!`](./wiring/delegate_components.md) builds the table that maps each component
to its provider, and [`check_components!`](./checking/check_components.md) asserts that the table is
complete and every dependency behind it is satisfied.
[`delegate_and_check_components!`](./checking/delegate_and_check_components.md) does both at once,
which suits simple wiring and getting started. Two providers appear in tables constantly:
[`UseContext`](./wiring/use_context.md), which routes back through the context's own implementation,
and [`UseDefault`](./wiring/use_default.md), which selects a component's default method bodies. When
a configuration file or a test has to pick the implementation, the three constructs for a [runtime
choice](./runtime-choice/index.md) take the provider from a field:
[`#[derive_dyn]`](./runtime-choice/derive_dyn.md), [`UseDyn`](./runtime-choice/use_dyn.md), and
[`AsDyn`](./runtime-choice/as_dyn.md). Underneath it all is
[`DelegateComponent`](./wiring/delegate_component.md), the trait the table is made of.

### Read values out of the context

An [`#[implicit]`](./fields/implicit.md) argument is the default way to read a field: it looks
like an ordinary function parameter and is filled from a same-named field on the context. The field
access itself comes from [`#[derive(HasField)]`](./fields/derive_has_field.md) and the
[`HasField`](./fields/has_field.md) trait, whose mutable form is
[`HasFieldMut`](./fields/has_field_mut.md). Four further traits sit underneath.
[`FieldGetter`](./fields/field_getter.md) and
[`MutFieldGetter`](./fields/mut_field_getter.md) are the provider-side forms of field
access, which a getter component is wired through, and
[`MapField`](./fields/map_field.md) with its provider-side mirror
[`FieldMapper`](./fields/field_mapper.md) reads through a field of a generic context,
where a chained `get_field` would need a lifetime bound on the field's type.

Getter traits are the sparing alternative, for the cases an implicit argument cannot reach.
[`#[cgp_auto_getter]`](./fields/cgp_auto_getter.md) generates one from the method name;
[`#[cgp_getter]`](./fields/cgp_getter.md) makes the getter a full component so the field it reads is
chosen by wiring, through [`UseField`](./fields/use_field.md), its borrowing form
[`UseFieldRef`](./fields/use_field_ref.md), or [`UseFields`](./fields/use_fields.md), which
reads the field named after each method.
[`ChainGetters`](./fields/chain_getters.md) reaches a field on a nested context, and
[`MRef`](./fields/mref.md) is the return type of a getter that may lend or produce its value.

### Declare what an implementation needs

These attributes state what an implementation needs, and they divide by whether the requirement
stays private to it. [`#[uses]`](./dependencies/uses.md) imports the traits the body depends on and
[`#[use_provider]`](./dependencies/use_provider.md) does the same for an inner provider in a
higher-order provider. Both land on the implementation alone, so a caller never sees them. Where a
requirement should instead be part of what the trait promises, [`#[extend]`](./dependencies/extend.md)
adds it as a supertrait and [`#[extend_where]`](./dependencies/extend_where.md) as a predicate on the
generated trait itself. When the body needs a type that a field of the context fixes,
[`#[impl_generics]`](./dependencies/impl_generics.md) declares the parameter on the implementation
alone, so callers never name it.

### Let each context choose a type

[`#[cgp_type]`](./abstract-types/cgp_type.md) defines an abstract-type component, such as an error type, a
runtime, or a scalar, that each context fills in by wiring the component to
[`UseType<T>`](./abstract-types/use_type_provider.md), or to
[`UseDelegatedType`](./abstract-types/use_delegated_type.md) to resolve it through a table. Generic code
names such a type by importing it with [`#[use_type]`](./abstract-types/use_type.md), which is a
different thing from the `UseType` provider despite the shared name. Beside the named components
sits [`HasType`](./abstract-types/has_type.md), CGP's tag-indexed abstract-type component, and
[`WithProvider`](./wiring/with_provider.md) is the adapter that lets a foundational provider
stand in as a named component's, usually written through one of its aliases:
[`WithType`](./wiring/with_type.md), [`WithField`](./wiring/with_field.md),
[`WithFieldRef`](./wiring/with_field_ref.md), [`WithContext`](./wiring/with_context.md), and
[`WithDelegatedType`](./wiring/with_delegated_type.md).

### Handle errors

[`HasErrorType`](./error-handling/has_error_type.md) gives a context one shared error type,
[`CanRaiseError`](./error-handling/can_raise_error.md) constructs it from a source error, and
[`CanWrapError`](./error-handling/can_wrap_error.md) attaches detail to it. The interchangeable
strategies that satisfy them, such as `RaiseFrom`, `ReturnError`, and `DebugError`, are the [error
providers](./error-handling/index.md).

### Compute things

The [handler family](./handlers/components/index.md) models computation along three axes: synchronous
or async, fallible or not, taking an input or not. [`Computer`](./handlers/components/computer.md) is
the plain synchronous transform, [`TryComputer`](./handlers/components/try_computer.md) adds
fallibility, [`Handler`](./handlers/components/handler.md) is the general async and fallible case,
and [`Producer`](./handlers/components/producer.md) is the input-free one.
[`CanRun`](./handlers/components/runner.md) runs tasks, [`CanSendRun`](./handlers/components/send_runner.md) is its
`Send`-future variant, and [`HasRuntime`](./handlers/components/has_runtime.md) with
[`HasRuntimeType`](./handlers/components/has_runtime_type.md) supplies the runtime they run on. `Computer`,
`TryComputer`, and `Handler` also have by-reference siblings, and `Computer` has async ones:
[`ComputerRef`](./handlers/components/computer_ref.md),
[`TryComputerRef`](./handlers/components/try_computer_ref.md),
[`HandlerRef`](./handlers/components/handler_ref.md),
[`AsyncComputer`](./handlers/components/async_computer.md), and
[`AsyncComputerRef`](./handlers/components/async_computer_ref.md). Each is a component with its own
page under the [handler family](./handlers/components/index.md).

Providers in this family are written from plain functions with
[`#[cgp_computer]`](./handlers/components/cgp_computer.md) and [`#[cgp_producer]`](./handlers/components/cgp_producer.md), and
composed with the [handler combinators](./handlers/combinators/index.md), the [dispatch
combinators](./handlers/dispatch/index.md), and the [monad providers](./handlers/monads/index.md)
built on the monad traits: [`MonadicBind`](./handlers/monads/monadic_bind.md),
[`ContainsValue`](./handlers/monads/contains_value.md), [`LiftValue`](./handlers/monads/lift_value.md),
and [`MonadicTrans`](./handlers/monads/monadic_trans.md).
[Enum dispatch](./enum-dispatch/index.md) sends an enum to the implementation for its current
variant.

### Work with a type's structure

These let generic code build and read structs and enums by their fields and variants without naming
the concrete type. What a type opts in with is a derive:
[`#[derive(CgpData)]`](./extensible-data/shapes/derive_cgp_data.md) is the umbrella one, with
[`#[derive(CgpRecord)]`](./extensible-data/shapes/derive_cgp_record.md) and
[`#[derive(CgpVariant)]`](./extensible-data/shapes/derive_cgp_variant.md) as its struct and enum faces, and its
individual slices are [`#[derive(HasFields)]`](./extensible-data/shapes/derive_has_fields.md),
[`#[derive(BuildField)]`](./extensible-data/shapes/derive_build_field.md),
[`#[derive(ExtractField)]`](./extensible-data/shapes/derive_extract_field.md), and
[`#[derive(FromVariant)]`](./extensible-data/shapes/derive_from_variant.md).

Each of those generates traits, and the traits are where the operations live. The whole-shape view is
[`HasFields`](./extensible-data/shapes/has_fields.md) with its conversions [`ToFields`](./extensible-data/shapes/to_fields.md) and
[`FromFields`](./extensible-data/shapes/from_fields.md); the builder family runs from
[`HasBuilder`](./extensible-data/builder-traits/has_builder.md) through [`BuildField`](./extensible-data/builder-traits/build_field.md) to
[`FinalizeBuild`](./extensible-data/builder-traits/finalize_build.md); the extractor family runs from
[`HasExtractor`](./extensible-data/extraction/has_extractor.md) through [`ExtractField`](./extensible-data/extraction/extract_field.md) to
[`FinalizeExtract`](./extensible-data/extraction/finalize_extract.md), with
[`FromVariant`](./extensible-data/extraction/from_variant.md) constructing rather than deconstructing. Underneath sit the
presence markers of [`MapType`](./extensible-data/maps/map_type.md), the list algebra of
[`AppendProduct`](./extensible-data/maps/append_product.md), the structural casts
[`CanUpcast`](./extensible-data/casts/can_upcast.md) and [`CanBuildFrom`](./extensible-data/casts/can_build_from.md), and the
optional-field extensions starting at
[`HasOptionalBuilder`](./extensible-data/optional-fields/has_optional_builder.md). Each entry in a shape is a
[`Field`](./type-level/field.md).

Those families run to a good many traits, most of which you read rather than write. The table below is
the whole set, so that a name met in an expansion or an error message can be looked up from here.

| Family | The traits in it |
|---|---|
| The shape | [`HasFields`](./extensible-data/shapes/has_fields.md), [`HasFieldsRef`](./extensible-data/shapes/has_fields_ref.md), [`ToFields`](./extensible-data/shapes/to_fields.md), [`FromFields`](./extensible-data/shapes/from_fields.md), [`ToFieldsRef`](./extensible-data/shapes/to_fields_ref.md) |
| Building a record | [`HasBuilder`](./extensible-data/builder-traits/has_builder.md), [`IntoBuilder`](./extensible-data/builder-traits/into_builder.md), [`BuildField`](./extensible-data/builder-traits/build_field.md), [`TakeField`](./extensible-data/builder-traits/take_field.md), [`UpdateField`](./extensible-data/builder-traits/update_field.md), [`PartialData`](./extensible-data/builder-traits/partial_data.md), [`FinalizeBuild`](./extensible-data/builder-traits/finalize_build.md) |
| Taking an enum apart | [`HasExtractor`](./extensible-data/extraction/has_extractor.md), [`HasExtractorRef`](./extensible-data/extraction/has_extractor_ref.md), [`HasExtractorMut`](./extensible-data/extraction/has_extractor_mut.md), [`ExtractField`](./extensible-data/extraction/extract_field.md), [`FinalizeExtract`](./extensible-data/extraction/finalize_extract.md), [`FinalizeExtractResult`](./extensible-data/extraction/finalize_extract_result.md), [`FromVariant`](./extensible-data/extraction/from_variant.md) |
| Converting between shapes | [`CanUpcast`](./extensible-data/casts/can_upcast.md), [`CanDowncast`](./extensible-data/casts/can_downcast.md), [`CanDowncastFields`](./extensible-data/casts/can_downcast_fields.md), [`CanBuildFrom`](./extensible-data/casts/can_build_from.md) |
| Optional and defaulted fields | [`HasOptionalBuilder`](./extensible-data/optional-fields/has_optional_builder.md), [`ToOptional`](./extensible-data/optional-fields/to_optional.md), [`SetOptional`](./extensible-data/optional-fields/set_optional.md), [`FinalizeOptional`](./extensible-data/optional-fields/finalize_optional.md), [`CanFinalizeWithDefault`](./extensible-data/optional-fields/can_finalize_with_default.md), [`CanBuildWithDefault`](./extensible-data/optional-fields/can_build_with_default.md) |
| Field state, and changing it | [`MapType`](./extensible-data/maps/map_type.md), [`MapTypeRef`](./extensible-data/maps/map_type_ref.md), [`TransformMap`](./extensible-data/maps/transform_map.md), [`TransformMapFields`](./extensible-data/maps/transform_map_fields.md), [`TransformMapDefault`](./extensible-data/optional-fields/transform_map_default.md), [`TransformOptional`](./extensible-data/optional-fields/transform_optional.md) |
| Computing a shape | [`AppendProduct`](./extensible-data/maps/append_product.md), [`ConcatProduct`](./extensible-data/maps/concat_product.md), [`MapFields`](./extensible-data/maps/map_fields.md) |

### Keep large wiring manageable

[`cgp_namespace!`](./namespaces/cgp_namespace.md) defines a reusable, inheritable wiring table that many
contexts can join, which is how top-level wiring stays short as component counts grow. It works
through [`RedirectLookup`](./namespaces/redirect_lookup.md), which re-routes a lookup along a
[`Path!`](./namespaces/path.md), together with the three lookup traits that resolve inherited and
per-type defaults: [`DefaultNamespace`](./namespaces/default_namespace.md) for a key that is a
component alone, and [`DefaultImpls1`](./namespaces/default_impls1.md) and
[`DefaultImpls2`](./namespaces/default_impls2.md) when the key carries one further type or
two. A component registers into a namespace under a path prefix with
[`#[prefix(...)]`](./namespaces/prefix.md), and a provider registers itself as one of those defaults
with [`#[default_impl(...)]`](./namespaces/default_impl.md). The `open` statement of
[`delegate_components!`](./wiring/delegate_components.md) is a lightweight special case of the same
mechanism, and it supersedes the older [`UseDelegate`](./wiring/use_delegate.md) tables and the
[`#[derive_delegate]`](./wiring/derive_delegate.md) attribute that generates them.

### Understand a generated type or an error

These are the type-level building blocks the rest of CGP is made of, and the place to look when a
generated type or an error names one you did not write. [`PhantomData`](./type-level/phantom_data.md) is
the one to start with: it is what lets a provider or a tag carry a type without storing a value of
it, and it underlies most of the rest. You write the lists through sugar, with
[`Symbol!`](./type-level/symbol.md) for a field name, [`Product!`](./type-level/product.md) for a record
list, [`Sum!`](./type-level/sum.md) for its dual, and [`Path!`](./namespaces/path.md) for a route, and you
name a whole struct or enum shape with [`Struct!`](./extensible-data/shapes/struct.md) or
[`Enum!`](./extensible-data/shapes/enum.md), written as the body of its declaration. You only
need to recognize the [lists](./type-level/index.md) they expand into, [`Cons`](./type-level/cons.md) and
[`Nil`](./type-level/nil.md), [`Either`](./type-level/either.md) and [`Void`](./type-level/void.md),
[`Chars`](./type-level/chars.md), and [`PathCons`](./namespaces/path_cons.md), when one shows up in an error.
Each entry in a record or a variant is a [`Field`](./type-level/field.md), tagged by a
[`Symbol!`](./type-level/symbol.md) or an [`Index`](./type-level/index_type.md), and
[`Life`](./type-level/life.md) lifts a lifetime into a type where the wiring needs one.
[`MRef`](./fields/mref.md) is the odd one out, a runtime value a getter returns rather than a
type-level marker. Two traits turn a type-level string back into runtime data:
[`StaticString`](./type-level/static_string.md) decodes it into a constant, and
[`StaticFormat`](./type-level/static_format.md) writes it into a formatter, which is what
makes it printable. [`ConcatPath`](./namespaces/concat_path.md) joins two paths at the type
level.

When wiring fails, three traits are what you will see named:
[`DelegateComponent`](./wiring/delegate_component.md),
[`IsProviderFor`](./checking/is_provider_for.md), which is what makes a missing dependency show up by
name, and [`CanUseComponent`](./checking/can_use_component.md), which is what a check asserts. The
[compile errors](./errors.md) page covers the recurring failures and how to read them.

If what you are missing is a *word* rather than a construct, such as environmental context,
impl-side dependency, or type class, the [glossary](./glossary.md) defines the terms this
documentation uses and links to the page that explains each one.

## Looking for a name you don't see?

Almost every construct has a page of its own. The exceptions are names that are not separately
*constructs*: a **marker** is a type implementing a trait, an **alias** is another spelling of a
construct, and a **variant** differs from a base construct by one axis. A component's **consumer
trait** shares a page with its provider trait, and the **helper traits and generated types** a
construct uses are explained on its page. Each is documented on the page of the thing it belongs to.
If you arrived knowing one of these names, this is where it lives.

| Looking for | It's on |
|---|---|
| `#[cgp_new_provider]` | [`#[cgp_provider]`](./components/cgp_provider.md) |
| `Symbol` (the type, not the `Symbol!` macro) | [`Symbol!`](./type-level/symbol.md) and [`Chars`](./type-level/chars.md) |
| `IdentMonadic`, `OkMonadic`, `ErrMonadic`, `OkMonadicTrans`, `ErrMonadicTrans` | [Monad providers](./handlers/monads/index.md) |
| `MatchWithHandlersRef`, `MatchWithHandlersMut` | [`MatchWithHandlers`](./handlers/dispatch/match_with_handlers.md) |
| `MatchFirstWithHandlersRef`, `MatchFirstWithHandlersMut`, and the `MatchFirstWithValueHandlers` and `MatchFirstWithFieldHandlers` forms | [`MatchFirstWithHandlers`](./handlers/dispatch/match_first_with_handlers.md) |
| `MatchWithValueHandlersRef`, `MatchWithValueHandlersMut` | [`MatchWithValueHandlers`](./handlers/dispatch/match_with_value_handlers.md) |
| `MatchWithFieldHandlersRef` | [`MatchWithFieldHandlers`](./handlers/dispatch/match_with_field_handlers.md) |
| `ExtractFirstFieldAndHandle`, `HandleFirstFieldValue` | [`ExtractFieldAndHandle`](./handlers/dispatch/extract_field_and_handle.md), [`HandleFieldValue`](./handlers/dispatch/handle_field_value.md) |
| `DispatchMatchers` | [`MatchWithHandlers`](./handlers/dispatch/match_with_handlers.md) |
| `ToFieldHandlers`, `HasFieldHandlers`, `MapFieldHandler`, `MapExtractFieldAndHandle`, `MapExtractFirstFieldAndHandle` | [`MatchWithFieldHandlers`](./handlers/dispatch/match_with_field_handlers.md) |
| `ToBuildAndMergeHandler` | [`BuildAndMergeOutputs`](./handlers/dispatch/build_and_merge_outputs.md) |
| `IsPresent`, `IsNothing`, `IsVoid`, `IsOptional` | [`MapType`](./extensible-data/maps/map_type.md) |
| `IsRef`, `IsMut`, `IsOwned` | [`MapTypeRef`](./extensible-data/maps/map_type_ref.md) |
| `product!` (the value-level form) | [`Product!`](./type-level/product.md) |
| `CanCompute`, `CanComputeRef`, `CanComputeAsync`, `CanComputeAsyncRef` | [`Computer`](./handlers/components/computer.md), [`ComputerRef`](./handlers/components/computer_ref.md), [`AsyncComputer`](./handlers/components/async_computer.md), [`AsyncComputerRef`](./handlers/components/async_computer_ref.md) |
| `CanTryCompute`, `CanTryComputeRef`, `CanHandle`, `CanHandleRef`, `CanProduce` | [`TryComputer`](./handlers/components/try_computer.md), [`TryComputerRef`](./handlers/components/try_computer_ref.md), [`Handler`](./handlers/components/handler.md), [`HandlerRef`](./handlers/components/handler_ref.md), [`Producer`](./handlers/components/producer.md) |
| `ErrorOf`, `ErrorOnly` | [`HasErrorType`](./error-handling/has_error_type.md) |
| `IsFieldBuilderStep`, `IsRecordBuilderStep` | [`#[builder]`](./extensible-data/builder-functions/builder.md) |
| `IsCompositeBuilderStep` | [`#[cgp_builder]`](./extensible-data/builder-functions/cgp_builder.md) |
| `TypeOf` | [`HasType`](./abstract-types/has_type.md) |
| `RuntimeOf` | [`HasRuntimeType`](./handlers/components/has_runtime_type.md) |
| `FieldsBuilder`, `FieldsExtractor` | [`CanBuildFrom`](./extensible-data/casts/can_build_from.md), [`CanUpcast`](./extensible-data/casts/can_upcast.md) |
| `TryPromoteProviders` | [`PipeMonadic`](./handlers/monads/pipe_monadic.md) |
| `__Partial{Name}`, `__PartialRef{Name}` (a derive's companion types) | [`#[derive(BuildField)]`](./extensible-data/shapes/derive_build_field.md), [`#[derive(ExtractField)]`](./extensible-data/shapes/derive_extract_field.md) |
| `{Name}Component` (a component's marker) | [`#[cgp_component]`](./components/cgp_component.md) |
| `#[check_trait(...)]`, `#[check_providers(...)]` | [`check_components!`](./checking/check_components.md) |
| `#[check_params(...)]`, `#[skip_check]` | [`delegate_and_check_components!`](./checking/delegate_and_check_components.md) |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
