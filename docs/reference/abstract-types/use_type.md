---
title: '#[use_type] — import an abstract type'
description: 'Use an abstract type of a CGP context by its bare name: imports from several traits, renames, fixed types, other contexts, and the expansion.'
sidebar_label: '#[use_type]'
sidebar_position: 2
slug: /reference/attributes/use_type
---

# `#[use_type]`

`#[use_type]` imports an [abstract type](./index.md) of [Context-Generic Programming
(CGP)](/docs/), so that a definition can write `Error` in place of `<Self as HasErrorType>::Error`.

```rust
use cgp::prelude::*;

#[cgp_component(Loader)]
#[use_type(HasErrorType.Error)]
pub trait CanLoad {
    fn load(&self, path: &str) -> Result<String, Error>;
}
```

`Error` is the error type that the [context](/docs/reference/glossary#context) chooses. The trait
`CanLoad` now has `HasErrorType` as a supertrait.

## Forms

The argument is a trait, a dot, and the name of its associated type:

| Argument | What it imports |
| --- | --- |
| `HasScalarType.Scalar` | `Scalar` |
| `errors::HasErrorType.Error` | `Error`, from a trait that is not in scope |
| `HasFooType<X>.Foo` | `Foo`, from a trait with an argument |
| `HasFooType.{Foo, Bar}` | Two types of one trait |
| `HasFooType.{Foo as MyFoo}` | `Foo`, under the name `MyFoo` |
| `HasScalarType.{Scalar = f64}` | `Scalar`, which [has to be `f64`](#a-fixed-type) |
| `HasScalarType.Scalar in Types` | `Scalar` [of the type `Types`](#a-type-of-another-context) |
| `Transfers.{open Amount}` | `Amount` of a module, [with its fields](./use_type_open.md) |

Separate several imports with commas, as
`#[use_type(HasUserIdType.UserId, HasErrorType.Error)]`. Several attributes on one definition mean
the same. Each name can be imported once, so take `as` for the same type of two traits, as in
`HasFooType<X>.{Foo as FooX}, HasFooType<Y>.{Foo as FooY}`.

### Where it stands

The attribute stands beside the macro of a definition. A trait has no impl that could carry a fixed
type, so the macros for traits take fewer forms:

| Macro | Plain | Fixed with `=` | With `open` |
| --- | --- | --- | --- |
| [`#[cgp_fn]`](../functions/cgp_fn.md), [`#[cgp_impl]`](../components/cgp_impl.md), [`#[cgp_module]`](../functions/cgp_module.md), [`#[cgp_builder]`](../extensible-data/builder-functions/cgp_builder.md) | yes | yes | yes |
| [`#[cgp_component]`](../components/cgp_component.md), [`#[cgp_type]`](./cgp_type.md), [`#[cgp_getter]`](../fields/cgp_getter.md), [`#[cgp_auto_getter]`](../fields/cgp_auto_getter.md) | yes | no | no |

### Where the name works

The macro replaces the name wherever it stands for a type:

| Position | Example | Replaced |
| --- | --- | --- |
| A type, also inside another one | `Vec<Scalar>`, `let x: Scalar`, `where Scalar: Copy` | yes |
| The header of a provider | `impl ErrorParser<Error>` | yes |
| In front of a function or a constant | `Scalar::default()` | yes |
| Another attribute | `#[uses(Into<Scalar>)]` | yes |
| The call of another macro | `vec![Scalar::default()]`, `Product![Scalar]` | no |
| In front of another type | `Pool::Conn` | no |
| A value | `let marker = Marker;` | no |

The last three rows differ from the others:

- **In the call of a macro,** write `<Self as HasScalarType>::Scalar`, or compute the value before
  the call.
- **For a type of an imported type,** import it as well, as
  `#[use_type(HasPoolType.Pool, IsPool.Conn in Pool)]`, or write `<Pool as IsPool>::Conn`.
- **A value** of that name, such as a unit struct, stays what it is.

An associated type of the definition itself is not imported. It keeps its `Self::`, and can stand
beside an import, as in `Result<Self::Output, Error>`.

### A fixed type

With `=`, an implementation says that it works for one choice only:

```rust
#[cgp_impl(new LoadFile)]
#[use_type(HasErrorType.{Error = anyhow::Error})]
impl Loader {
    fn load(&self, path: &str) -> Result<String, Error> {
        Ok(std::fs::read_to_string(path)?)
    }
}
```

Only a context with `anyhow::Error` can use `LoadFile`. The right side can name another import,
which ties two abstract types together. This import says that the hash has the type of the password:

```rust
#[use_type(HasPasswordType.Password, HasHashedPasswordType.{HashedPassword = Password})]
```

An import can also stand inside the type, as `HasTransactionType.{Transaction = Tx<Db>}` beside
`HasDbType.Db`.

### A type of another context

With `in Types`, the type comes from `Types`, which is usually a parameter:

```rust
#[cgp_fn]
#[use_type(HasScalarType.Scalar in Types)]
pub fn scaled<Types>(&self, #[implicit] factor: Scalar, value: Scalar) -> Scalar
where
    Scalar: Mul<Output = Scalar>,
{
    factor * value
}
```

You do not write the bound `Types: HasScalarType`, since the macro adds it. Generic callers of the
function have to repeat the bound, because Rust passes on only the supertraits of a trait. Without
it, this caller fails with `E0277`:

```rust
pub fn double<Context, Types>(context: &Context, value: Types::Scalar) -> Types::Scalar
where
    Context: Scaled<Types>,
    Types: HasScalarType,
{
    context.scaled(value)
}
```

### Imports that depend on each other

One import can name another, in its `in`, in the argument of its trait, and behind its `=`. In
`HasDbType.Db, HasPoolType<Db>.Pool`, the pool is that of the chosen database. The order in which
you write the imports does not matter, and only a cycle is refused.

## Expansion

The trait gets a supertrait, the impl a bound, and each name its full form:

```rust
#[cgp_fn]
#[use_type(HasScalarType.Scalar)]
pub fn scaled_width(&self, #[implicit] width: Scalar, factor: Scalar) -> Scalar
where
    Scalar: Mul<Output = Scalar>,
{
    width * factor
}
```

It becomes:

```rust
pub trait ScaledWidth: HasScalarType {
    fn scaled_width(&self, factor: <Self as HasScalarType>::Scalar)
        -> <Self as HasScalarType>::Scalar;
}

impl<__Context__> ScaledWidth for __Context__
where
    <Self as HasScalarType>::Scalar: Mul<Output = <Self as HasScalarType>::Scalar>,
    CopyField: ValueGetter<Self, Symbol!("width"), Value = <Self as HasScalarType>::Scalar>,
    Self: HasScalarType,
{
    fn scaled_width(&self, factor: <Self as HasScalarType>::Scalar)
        -> <Self as HasScalarType>::Scalar
    {
        let width: <Self as HasScalarType>::Scalar =
            <CopyField as ValueGetter<Self, Symbol!("width")>>::get_value(self, PhantomData);

        width * factor
    }
}
```

- **With a fixed type,** the bound on the impl is `Self: HasScalarType<Scalar = f64>`. The trait
  keeps the plain supertrait.
- **With `in Types`,** the trait and the impl get the bound `Types: HasScalarType`, and the trait
  gets no supertrait.
- **On a `#[cgp_impl]`,** only the impl changes, since the trait is there already.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html), the argument
of the attribute is:

```text
UseTypeArgs  -> UseTypeSpec ( `,` UseTypeSpec )* `,`?

UseTypeSpec  -> TypePath `.` TypeItems ( `in` TypePath )?

TypeItems    -> UseTypeIdent
              | `{` ( UseTypeIdent ( `,` UseTypeIdent )* `,`? )? `}`

UseTypeIdent -> `open` IDENTIFIER GenericArgs? ( `as` IDENTIFIER )?
              | IDENTIFIER ( `as` IDENTIFIER )? ( `=` Type )?
```

An empty list, as `HasScalarType.{}`, imports no name, and still adds the bound.

## Errors

**The key in place of the type.** Without the attribute, an import of
[the key](./index.md#the-type-and-its-key) makes a signature compile with the wrong type. Each
provider then fails with `E0053`, ``expected `ScalarTypeProviderComponent` ``. Remove that import,
and add `#[use_type]`.

**A parameter with the name of the import.** The import replaces it. In this trait, `report` takes
the error type of the context, and the compiler says nothing:

```rust
#[cgp_component(Reporter)]
#[use_type(HasErrorType.Error)]
pub trait CanReport<Error> {
    fn report(&self, error: Error);
}
```

Give the parameter another name, or the import, as `HasErrorType.{Error as ContextError}`. On a
`#[cgp_fn]`, such a parameter fails with `E0207`, and on a method of a provider with `E0053`.

**A fixed type on a trait** is refused, with
`Type equality constraints cannot be used in component trait definition`. Put it on the provider.

**Two fixed types that name each other,** as `{Foo = Bar}` and `{Bar = Foo}`, fail with an overflow
(`E0275`). Write only one of the two.

**A fixed type with its own name,** as `{Foo = Foo}`, does not mean the import. The compiler looks
for another `Foo` in scope, and reports `E0425` if there is none.

Source:
[`use_type/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/attributes/use_type)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
