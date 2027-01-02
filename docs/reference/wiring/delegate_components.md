---
title: 'delegate_components! — choose the providers'
description: 'Write the table that gives a Rust type its trait implementations in CGP: every key, operator, and statement, the forms it refuses, and its expansion.'
sidebar_label: 'delegate_components!'
sidebar_position: 1
slug: /reference/macros/delegate_components
---

# `delegate_components!`

`delegate_components!` writes the [table](./index.md) in which a type chooses a
[provider](/docs/reference/glossary#provider) for each of its components, in [Context-Generic
Programming (CGP)](/docs/).

```rust
use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_impl(new RectangleArea)]
impl AreaCalculator {
    fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }
}

#[derive(HasField)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

delegate_components! {
    Rectangle {
        AreaCalculatorComponent: RectangleArea,
    }
}
```

`rectangle.area()` now runs `RectangleArea`. The table does not check that `Rectangle` has the
fields of the provider. [`check_components!`](../checking/check_components.md) does that.

## Forms

A call has a target and a body in braces. In the body, all statements come first, and each ends with
a semicolon. The entries follow, with commas between them:

```rust
delegate_components! {
    App {
        open AreaCalculatorComponent;
        type scalar_type_provider::Scalar = f64;

        GreeterComponent: GreetHello,
        [LoaderComponent, SaverComponent]: UseFolder,

        @AreaCalculatorComponent.Rectangle: RectangleArea,
        @AreaCalculatorComponent.Circle: CircleArea,
    }
}
```

### The target {#defining-the-target-at-the-same-time}

The target is a type, such as `App`, `Pair<u8>`, or `&'a App`. Two additions can stand in front:

- **`new` declares the struct as well,** and makes it public. Use it for a [table that several types
  share](./index.md#a-table-that-several-types-share).
- **A list of parameters** makes a table for a whole family of types. Bounds stand in the list,
  since the macro takes no `where` clause:

  ```rust
  delegate_components! {
      <T: Clone> Stack<T> {
          GreeterComponent: GreetHello,
      }
  }
  ```

Both together declare a struct with parameters, as `<T> new StackComponents<T> { .. }` or
`<const N: usize> new ArrayComponents<N> { .. }`. Two blocks for one target add up, as long as no
key stands in both.

### A provider for each type: `open` {#choosing-a-provider-per-type-the-open-statement}

When a trait has a type parameter, as `CanCalculateArea<Shape>`, `open` lets the table choose a
provider for each type. It names the component. An entry for each type then starts with `@`, the
component, and a dot:

```rust
delegate_components! {
    App {
        open AreaCalculatorComponent;

        @AreaCalculatorComponent.Rectangle: RectangleArea,
        @AreaCalculatorComponent.{Circle, Ellipse}: CurveArea,
    }
}
```

`open { FooComponent, BarComponent };` opens several components. The trait needs no attribute for
this.

After the component, the path has one segment for each type parameter, in the order of the trait. A
lifetime has no segment. In this example, `ComputerComponent` has two parameters, the `Code` and the
`Input`:

```rust
delegate_components! {
    App {
        open ComputerComponent;

        @ComputerComponent.<Code> Code.Circle: DescribeCircle,
        @ComputerComponent.Area.Rectangle: RectangleArea,
        @ComputerComponent.Perimeter.Rectangle: RectanglePerimeter,
    }
}
```

- **`.<Code> Code.Circle`** has a parameter in place of the first type. It serves a `Circle` with
  any code.
- **`.Area.Rectangle`** serves one pair of types.
- **A shorter path,** as `@ComputerComponent.Area`, serves every input with this code.

A component with a [prefix](../namespaces/prefix.md) cannot be opened in a table that joins the
namespace of the prefix. Write its entries at the full path instead, as
`@app.AreaCalculatorComponent.Rectangle`.

### An abstract type: `type` {#the-type-statement}

`type` sets an [abstract type](../abstract-types/index.md) of the target. The left side is the key
that [`#[cgp_type]`](../abstract-types/cgp_type.md) generates. It has the name of the type, and
stands in a module beside the trait:

```rust
use cgp::core::error::error_type_provider::Error;
use cgp::prelude::*;

pub struct App;

delegate_components! {
    App {
        type Error = anyhow::Error;
    }
}
```

The same entry without the statement is `ErrorTypeProviderComponent: UseType<anyhow::Error>`. The
left side can have any form of a [key](#the-key-forms):

| Left side | Example |
| --- | --- |
| The key, by its short or its full name | `type Width = u32;`, `type WidthTypeProviderComponent = u32;` |
| The key through its module, without an import | `type width_type_provider::Width = u32;` |
| Several keys | `type [Width, Height] = u32;` |
| A key with an argument | `type Value<NameTag> = String;` |
| A key with a parameter, which stands in front | `type <Tag> Value<Tag> = Vec<Tag>;` |
| A path, where the type has a prefix | `type @cgp.core.error.Error = String;` |
| A path to several keys | `type @app.size.{Width, Height} = u32;` |
| A type of a trait with a parameter, after `open Label;` | `type @Label.u32 = String;` |

The compiler refuses a key that is not one of an abstract type. With `std::fmt::Error` in scope in
place of the key, `type Error = String;` fails, and [`cargo cgp
check`](/docs/tooling/cargo-cgp/check) names the right one:

```text
error[E0277]: [CGP-E063] `std::fmt::Error` is not the key of an abstract type, but a `type` statement binds one
  = help: name the key of `HasErrorType` instead: `cgp::core::error::error_type_provider::Error`
```

Two mistakes compile, and do something else:

- **The same word on both sides.** `type Label = Label;` sets the type to the key itself. If you
  mean a struct `Label` of your own, name the key by its path, as
  `type label_type_provider::Label = Label;`.
- **A dot in place of `::` in a path.** `type @app.size.width_type_provider.Width = u32;` writes an
  entry that nothing reads. Inside one segment, the separator is `::`. A check finds this mistake.

### Keys {#the-key-forms}

The left side of an entry has one of these forms:

- **A type,** usually the key of a component. It can have parameters of its own, as
  `<T: Clone> ListComponent<T>: ShowList`.
- **A list,** as `[FooComponent, BarComponent]: FooBarProvider`, for an entry for each element. Each
  element brings its own parameters, as `[<T> FooKey<T>, BarComponent]`.
- **A path,** which starts with `@`. It is for a component behind `open`, or in a
  [namespace](../namespaces/index.md).

The key has to use each parameter that it declares (`E0207`), and the parameter needs another name
than those of the target (`E0403`).

In a path, a word in lowercase is a name, unless it is a primitive type such as `u8`. Anything else
is a type. [`Path!`](../namespaces/path.md) has the exact rule. A segment can have parameters, as
`@ShowerComponent.<'a, T> &'a T`. Write `T: ?Sized` if it should match a type such as `str`.

Two kinds of brackets stand for several paths:

| Brackets | Stand for | Example |
| --- | --- | --- |
| `[..]` | Alternatives for one segment, and the path can go on | `@app.[FooComponent, BarComponent].[u8, u16]` has four paths |
| `{..}` | Alternatives for the whole rest, of any length | `@app.{FooComponent, BarComponent.{u8, u16}}` has three paths |

A list or a pair of brackets can be empty, and then gives no entry. To name a slice type as a key,
double the brackets, as in `@ShowerComponent.[[u8]]`, because `[u8]` is a list with one element.

### Operators {#the-operators}

The operator says what the value means:

| Entry | The provider for the key |
| --- | --- |
| `Key: Provider` | `Provider` |
| `Key -> Table` | The provider that `Table` has for the same key |
| `Key => @path` | The provider at this path in the same table |

Each operator works with every form of a key. Use `:` for an entry, also with a shared table. With
`->`, the compiler asks at once whether `Table` has the key, and rustc reports a missing one twice
(`E0277`). With `:`, a missing key fails only in a check. With `=>`, several components can share
one entry:

```rust
delegate_components! {
    App {
        [LoaderComponent, SaverComponent] => @storage,

        @storage: UseFolder,
    }
}
```

A redirect of a path keeps the rest of it. After `@app => @mine`, the entry for
`@app.GreeterComponent` is looked up at `@mine.GreeterComponent`. The path behind `=>` takes neither
brackets nor parameters.

### Namespace statements {#the-namespace-statements}

Two more statements bring in the entries of a [namespace](../namespaces/index.md):

- **`namespace AppNamespace;`** [joins one namespace](../namespaces/cgp_namespace.md#joining). Its
  name is a single word, so import it first.
- **`for <T, Provider> in Defaults { .. }`** [copies the entries of a
  namespace](../namespaces/cgp_namespace.md#copying-entries-with-a-loop), under keys that you write
  in the braces.

Statements can stand in any order, as long as all of them come before the first entry.

### Attributes

A table with `new` takes a doc comment, which goes to the struct. Every other attribute is refused,
with `unsupported attribute`. This includes `#[cfg(..)]` on an entry. To choose providers for a
test, write a second type with a table of its own. If an entry depends on a feature of your crate,
put it in a block of its own, and the `#[cfg(..)]` in front of this call.

### Nested tables

Older code chooses a provider for each type with a second table, which it declares inside the entry:

```rust
delegate_components! {
    App {
        AreaCalculatorComponent: UseDelegate<new AreaComponents {
            Rectangle: RectangleArea,
            Circle: CircleArea,
        }>,
    }
}
```

The trait needs [`#[derive_delegate]`](./derive_delegate.md) for it, whose page describes this form.
New code uses `open`. For code that you have to change, these rules hold:

- **The name in front of `<new ..>`** is a single word, so import it. A path such as
  `cgp::prelude::UseDelegate` fails with ``expected `,` ``.
- **The parameters of the inner table** have no bounds, and a constant has its type, as
  `new ArrayTable<const N: usize> { .. }`.
- **Any mistake in the syntax inside the braces** also gives ``expected `,` ``, at the name of the
  inner table. Move the table into a block of its own to see the real message.

### Refused forms

The macro refuses these forms, with a message that does not always name the cause:

| Form | Message | Write instead |
| --- | --- | --- |
| `open FooComponent;` after an entry | ``expected `:` `` | The statement first |
| `open FooComponent, BarComponent;` | ``expected `;` `` | `open { FooComponent, BarComponent };` |
| `type Width = u32,` | ``expected `;` `` | `type Width = u32;` |
| `type app.Width = u32;` | ``expected `=` `` | `type @app.Width = u32;` |
| `type Value<T> = Vec<T>;` | `E0425` | `type <T> Value<T> = Vec<T>;` |
| `@app.{Foo, Bar}.u8: P` | ``expected `:` `` | `@app.[Foo, Bar].u8: P` |
| `<T> [FooKey<T>, BarComponent]: P` | `expected square brackets` | `[<T> FooKey<T>, BarComponent]: P` |
| `<T = u8> FooKey<T>: P` | `invalid impl generics syntax` | No default |
| `<Foo as Trait>::Key: P` | ``expected `,` `` | An alias, `type Key = <Foo as Trait>::Key;` |
| `open::FooComponent: P`, for a module `open` | ``expected `;` `` | `self::open::FooComponent: P` |
| `namespace shapes::ShapeNamespace;` | ``expected `;` `` | The name alone, with an import |
| `<T> App<T> where T: Clone { .. }` | `expected curly braces` | `<T: Clone> App<T> { .. }` |
| `pub new Name { .. }` | ``expected one of: `for` ``, and more | `new Name { .. }` |
| Two targets in one call | `unexpected token` | A call for each |
| `type Width: Copy = u32;` | ``expected `=` `` | No bound, since the trait has it |
| `type @app.size = u32;`, a path without a key | `this path names no component` | `type @app.size.Width = u32;` |
| `type @MyApp.Width = u32;`, a path that starts with a type of your own | `is not the key of an abstract type` | `@MyApp.Width: UseType<u32>` |

`new` has an open bug with the parameters of the struct. It refuses an unsized one, so
`<T: ?Sized> new BoxComponents<T>` fails with `E0277`. It also reads every argument as the name of a
parameter. `new ByteComponents<u8>` therefore compiles, and declares a struct with a parameter that
is called `u8`. Only a warning about this name shows the mistake. In both cases, declare the struct
by hand, and leave out `new`.

## Expansion {#under-the-hood}

An entry becomes two impls. The first is the entry itself, as an impl of
[`DelegateComponent`](./delegate_component.md). The second states the needs of the provider, so that
an error can name them. Its trait is [`IsProviderFor`](../checking/is_provider_for.md):

```rust
impl DelegateComponent<AreaCalculatorComponent> for Rectangle {
    type Delegate = RectangleArea;
}

impl<__Context__, __Params__: ?Sized>
    IsProviderFor<AreaCalculatorComponent, __Context__, __Params__> for Rectangle
where
    RectangleArea: IsProviderFor<AreaCalculatorComponent, __Context__, __Params__>,
{
}
```

[`#[cgp_component]`](../components/cgp_component.md#expansion) generates the impls that read the
entry. With `new`, the macro also writes `pub struct Name;`, or a struct with a `PhantomData` field
if it has parameters.

The other forms change the key and the `Delegate`, and a list repeats both impls for each element:

| Form | Key | `Delegate` |
| --- | --- | --- |
| `Key -> Table` | `Key` | `<Table as DelegateComponent<Key>>::Delegate`, with the bound `Table: DelegateComponent<Key>` |
| `Key => @path` | `Key` | `RedirectLookup<App, Path!(@path)>` |
| `open FooComponent;` | `FooComponent` | `RedirectLookup<App, Path!(@FooComponent)>` |
| `type Key = T;` | `Key` | `UseType<T>`, with the bound `TypeKey<Key>: Sized` |
| `@FooComponent.u8: P` | `PathCons<FooComponent, PathCons<u8, __Wildcard__>>` | `P` |
| `@app => @mine` | `PathCons<Symbol!("app"), __Wildcard__>` | `RedirectLookup<App, PathCons<Symbol!("mine"), __Wildcard__>>` |

`__Wildcard__` is a parameter of the impl, so the entry for a path serves every longer path too.
[`RedirectLookup`](../namespaces/redirect_lookup.md) adds the type parameters of the trait to its
path, and looks up the result. Only the key of an abstract type satisfies the bound on
[`TypeKey`](../abstract-types/is_type_component.md).
[`cgp_namespace!`](../namespaces/cgp_namespace.md) shows the impls for its two statements.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html):

```text
DelegateComponents -> OuterAttribute* Generics? `new`? TargetType `{` TableBody `}`

TargetType    -> Type

TableBody     -> Statement* ( Mapping ( `,` Mapping )* `,`? )?

Statement     -> TypeStmt | OpenStmt | NamespaceStmt | ForStmt

TypeStmt      -> `type` Key `=` Type `;`

OpenStmt      -> `open` ( `{` ( Type ( `,` Type )* `,`? )? `}` | Type ) `;`

NamespaceStmt -> `namespace` IDENTIFIER `;`

ForStmt       -> `for` `<` IDENTIFIER `,` IDENTIFIER `>` `in` TypePath GenericArgs? WhereClause?
                 `{` ( NormalMapping ( `,` NormalMapping )* `,`? )? `}`

Mapping       -> NormalMapping
               | Key `->` ProviderValue
               | Key `=>` PathValue

NormalMapping -> Key `:` ProviderValue

Key           -> SingleKey | MultiKey | PathKey
SingleKey     -> Generics? Type
MultiKey      -> `[` ( SingleKey ( `,` SingleKey )* `,`? )? `]`
PathKey       -> Generics? `@` PathHead

PathHead      -> KeySegment ( `.` PathHead )?
               | `[` ( KeySegment ( `,` KeySegment )* `,`? )? `]` ( `.` PathHead )?
               | `{` ( PathHead ( `,` PathHead )* `,`? )? `}`

KeySegment    -> Generics? PathSegment

PathValue     -> `@` PathSegment ( `.` PathSegment )*

PathSegment   -> Type

ProviderValue -> Type
               | IDENTIFIER `<` `new` InnerTable `>`

InnerTable    -> IDENTIFIER BoundFreeGenerics? `{` TableBody `}`
```

`Generics` takes bounds and no defaults. `BoundFreeGenerics` is a list of lifetimes, types, and
`const N: usize`, without bounds and defaults.

## Errors

**Two entries for one key** fail with `E0119`. rustc reports it for both impls of the second entry.
`cargo cgp check` reports it once:

```text
error[E0119]: [CGP-E010] conflicting wiring: `App` wires component `GreeterComponent` twice
```

These conflicts are harder to see:

- **A path covers every longer path.** `@ComputerComponent.Area` conflicts with
  `@ComputerComponent.Area.Rectangle`.
- **A parameter matches every type.** `<T> Wrapper<T>` conflicts with `Wrapper<u64>`, and
  `@ComputerComponent.<Code> Code.Circle` with `@ComputerComponent.Area`.
- **A statement is an entry as well.** `open FooComponent;` conflicts with `FooComponent: P`.
- **A joined namespace has entries too.** After `namespace DefaultNamespace;`, the plain
  `type Error = String;` conflicts with the route of the error type. Write
  `type @cgp.core.error.Error = String;`.

Rust has no rule by which the more specific entry wins. Write an entry for each type, in place of a
general one with exceptions.

**A name that does not exist** gives Rust's `E0425`, or `E0782` for the name of a trait. Two
common causes are a provider without `new`, and the trait as the key in place of its component.
`cargo cgp check` names the [mistake in the
table](/docs/tooling/cargo-cgp/error-codes#unresolved-wiring-names):

```text
error[E0782]: [CGP-E040] the wiring key `CanGreet` is a consumer trait, but a key names a component
  = help: name its component instead: `GreeterComponent`
```

**A table for a type of another crate** takes your own components as plain keys. With a path, as
behind `open`, it fails with `E0117` and `E0210`, since neither the path nor the type belongs to
your crate.

Source:
[`types/delegate_component/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/delegate_component)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
