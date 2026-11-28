---
title: 'Attribute reference'
sidebar_label: 'Overview'
sidebar_position: 0
description: 'The modifier attributes that refine what a CGP macro generates: declaring dependencies, importing abstract types, and sourcing arguments from fields.'
---

# Attributes

In [Context-Generic Programming (CGP)](/docs/), an attribute here is a modifier, not a macro of its
own. Each one is an option that a host macro reads
to refine the trait or implementation it generates. The hosts are
[`#[cgp_impl]`](../macros/cgp_impl.md), [`#[cgp_fn]`](../macros/cgp_fn.md), and
[`#[cgp_component]`](../macros/cgp_component.md), together with the macros built on
`#[cgp_component]`. Each attribute works only on the hosts its page names. Anywhere else the compiler
usually reports it as an attribute it cannot find, and each page's Common mistakes names the
exceptions, such as a `#[prefix]` that `#[cgp_auto_getter]` accepts and drops. This page groups every attribute in
this section by the job it does, in roughly the order most CGP code uses them.

If you are new to CGP, start with the [reference overview](/docs/reference/) rather than here. This page
is the fuller guide, for a reader who already knows the essentials.

## Reading a value from the context

[`#[implicit]`](./implicit.md) marks a function argument that the macro reads from a same-named field
on the context rather than from the caller. The context is the type the method runs on, which supplies
the values it needs as its fields. A provider that needs a value then reads like an ordinary function
that takes it. It is the default way to read a context's field, and usually the first piece of CGP
anyone writes.

## Importing a dependency

These attributes declare what an implementation depends on, and each reads like an import. Most
dependencies belong on the implementation, where callers never see them. `#[extend]` and
`#[extend_where]` put a requirement on the generated trait instead, where every caller meets it.

[`#[uses]`](./uses.md) imports a consumer trait, or an ordinary Rust trait, that the context must
satisfy. This is the common case. [`#[use_type]`](./use_type.md) imports an [abstract type](/docs/reference/glossary#abstract-type) that another
component supplies, such as an error type, and lets the signature name it as a bare word instead of a
qualified path. [`#[use_provider]`](./use_provider.md) imports a provider trait that a named inner
provider must satisfy, which is the dependency a [higher-order provider](/docs/reference/glossary#higher-order-provider) declares.

[`#[extend]`](./extend.md) and [`#[extend_where]`](./extend_where.md) put the requirement on the generated
trait rather than on the implementation. `#[extend]` adds a [supertrait](/docs/reference/glossary#supertrait),
which every caller can rely on. `#[extend_where]` adds a `where` predicate that a supertrait cannot
express, which callers do not inherit: each caller must prove it, and the compiler checks it wherever
the trait is named.

## Naming a type the body needs

[`#[impl_generics]`](./impl_generics.md) declares a generic parameter on the generated implementation
alone, for a type that a field of the context fixes: a database handle, or a printable name. The trait
stays free of the parameter, so callers never name the type, and the compiler infers it from the field an
implicit argument reads. Use it first when a body needs a type that nobody chooses. Move to
[`#[use_type]`](./use_type.md) once a signature must name the type.

## Registering into a namespace

These attributes let a definition register itself into a [namespace](/docs/concepts/namespaces) at the
point where it is written, rather than in the namespace's own body. [`#[prefix]`](./prefix.md) goes on
a component and routes it under a path prefix, so contexts that join the namespace address it by that
path and a wiring table reads as a tree. [`#[default_impl]`](./default_impl.md) goes on a provider and
binds it as the namespace's default for a key. Use the prefix as soon as grouping helps a reader, and
the default once per-type defaults accumulate.

## Legacy

[`#[derive_delegate]`](./derive_delegate.md) generates the older `UseDelegate` dispatcher for a component
generic over a type parameter. The `open` statement of
[`delegate_components!`](../macros/delegate_components.md) replaced it for new code. The page remains
because you will meet the form in existing wiring and in CGP's own error and handler components.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
