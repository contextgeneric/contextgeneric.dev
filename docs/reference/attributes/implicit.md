---
title: '#[implicit] — arguments from context fields'
sidebar_label: '#[implicit]'
sidebar_position: 1
description: 'Source a function argument from a same-named field on the context, so an implementation reads what it needs without the caller passing it.'
---

# `#[implicit]`

Source a function argument from a same-named field on the context.

## Overview

In [Context-Generic Programming (CGP)](/docs/), `#[implicit]` lets a construct read a field value
from a generic **context** by naming the field like an ordinary function argument. The context is the type the method runs on, which supplies the
values it needs as its fields, and the macro hides the implicit argument from the public signature.

```rust
#[cgp_fn]
pub fn rectangle_area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
    width * height
}
```

A caller writes `rect.rectangle_area()` and passes nothing. The macro reads `width` and `height` from
the fields of `rect`. Any type with a `width` and a `height` field can call the method.

`#[implicit]` is shorter to write than the alternatives, such as
[`#[cgp_auto_getter]`](../macros/cgp_auto_getter.md) or the direct use of
[`HasField`](../traits/field-access/has_field.md). With those, you declare that the context has each
field and then fetch it by hand. So you have to understand the mechanism behind field access, such as
how a type-level [`Symbol!`](../macros/symbol.md) and a `PhantomData` tag work. `#[implicit]` keeps
all of that behind an argument that reads as `width: f64`, and the argument's *name* names the field.

So `#[implicit]` is the recommended way to read a context's own field, and usually the first piece of
CGP anyone writes. A reader who understands functions and arguments can write a working
context-generic function and
learn the machinery later, when they need it.

## Usage

`#[implicit]` is a bare marker on a typed argument. It takes no arguments of its own, and the macro
rejects a list or name-value spelling rather than ignoring it:

```rust
fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
    width * height
}
```

`#[implicit]` works only inside the macros that rewrite a function body into an implementation:
[`#[cgp_fn]`](../macros/cgp_fn.md) and the methods of a [`#[cgp_impl]`](../macros/cgp_impl.md) block. It
is not a macro of its own. Anywhere else, on an ordinary function or on a method of a
[`#[cgp_component]`](../macros/cgp_component.md) trait, nothing removes it, and the compiler reports
``cannot find attribute `implicit` in this scope``.

The argument's name is also the field's name. A raw identifier is read by its plain name, so
`#[implicit] r#type: &str` reads the field `type`.

The macro constrains where the attribute may appear. The function must take `self` first, because the
macro reads the field from `self`. The argument must be a bare identifier, not a destructuring or `mut`
pattern. And a **mutable** implicit argument carries further requirements of its own, covered in
[Mutable arguments](#mutable-arguments) below.

### How the argument's type decides the read

The body works with the argument's type, and the macro inserts the conversion from the stored field to
that type. The table below lists every case:

| The argument's type | The field's type | How it is read |
|---|---|---|
| An owned type (`f64`, `String`, a tuple, an array) | the same type | by reference, then `.clone()` |
| `&T` | `T` | by reference, no conversion |
| `&str` | any `'static` value implementing `AsRef<str>` | `.as_ref()` |
| `&[T]` | anything `AsRef<[T]>` | `.as_ref()` |
| `Option<&T>` | `Option<T>` | `.as_ref()` |
| `Option<&str>` | any `'static` `Option<U>` whose `U` implements `AsRef<str>` | `.option_as_ref()` |
| `&mut T` | `T` | mutably, no conversion |
| `&mut str` | a field implementing `AsMut<str>` | `.as_mut()` |
| `&mut [T]` | anything `AsMut<[T]>` | `.as_mut()` |
| `Option<&mut T>` | `Option<T>` | `.as_mut()` |
| `Option<&mut str>` | an `Option<U>` whose `U` derefs mutably to `str` | `.as_deref_mut()` |
| [`MRef<'a, T>`](../types/mref.md) | `T` | by reference, wrapped as `MRef::Ref(…)` |

The rows for `&str`, for an owned type, and for `MRef` are the ones most often misread. `&str` is the
case most often wanted and least obvious: the field can be a `String`, a `Cow<str>`, or a `Box<str>`,
and the argument borrows from it, so a context never has to store a `&str`. An owned argument *clones* the value. That is cheap for an
`f64` and costly for a large `String`, so take `&str` or `&T` wherever the body only needs to read. And
`MRef` is the owned-or-borrowed form. It reads a plain `T` field, gives the body a value that may be
either, and is the one reference-shaped row without a mutable counterpart.

The macro matches the `MRef` row by *shape* rather than by resolving the name: a single-segment `MRef`
with one lifetime argument and one type argument. Anything else spelled `MRef` falls into the owned row,
and the macro clones it. This is the one place where a small change to the type changes the read without
a warning.

The same conversions govern the [getter traits](/docs/reference/glossary#getter-trait), so learning them
once covers everywhere CGP reads a field. The one difference is where mutability comes from, which the
next section covers.

### Mutable arguments

An implicit argument is mutable when its type carries a `&mut`: the outer reference of a `&mut T`, a
`&mut str`, or a `&mut [T]`, or the inner reference of an `Option<&mut T>` or an `Option<&mut str>`.
A mutable argument reads through [`HasFieldMut`](../traits/field-access/has_field_mut.md) and
`get_field_mut` rather than through [`HasField`](../traits/field-access/has_field.md) and
`get_field`, so it borrows the field for writing.

A mutable argument requires a `&mut self` receiver, because a function cannot borrow a field mutably
through a shared `&self`. It must also be the only implicit argument on its function, because reading
one field mutably borrows the whole context exclusively and cannot coexist with any other field read.

Mutability follows the *argument's* type rather than the receiver's. An argument carrying a `&mut` reads
mutably, and every other argument, an `MRef` included, reads through a shared borrow. A `&mut self`
function may therefore still take any number of immutable implicit arguments, as long as none of them is
mutable. A getter trait works the other way, taking its mode from its receiver, so this is the one rule
that does not carry over from getters.

To get a mutable local from a field the body only reads, take the argument immutably and clone it inside
the body. `#[implicit]` rejects a `mut` binding on the argument itself, because a mutable argument means
a mutable field borrow rather than a mutable local copy.

## Examples

A complete trait, and a context that qualifies for it by having the right fields:

```rust
use cgp::prelude::*;

#[cgp_fn]
pub fn rectangle_area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
    width * height
}

#[derive(HasField)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

pub fn print_area(rect: &Rectangle) {
    println!("area = {}", rect.rectangle_area());
}
```

`Rectangle` derives [`HasField`](../derives/derive_has_field.md), and that derive is all it needs to
qualify. The program does not wire anything. `Rectangle` is a [value context](/docs/reference/glossary#value-context): the data the method
computes on is the context itself.

A mutable argument modifies a field in place. It is the function's only implicit argument, under a
`&mut self` receiver:

```rust
#[cgp_fn]
pub fn shout(&mut self, #[implicit] name: &mut str) {
    name.make_ascii_uppercase();
}
```

Inside a [`#[cgp_impl]`](../macros/cgp_impl.md) provider the attribute behaves the same way and mixes
with the method's ordinary arguments. This fragment assumes a `StorageObjectFetcher` component
whose `fetch_storage_object(&self, object_id: &str) -> anyhow::Result<Vec<u8>>` method is defined
elsewhere. The macro removes the implicit arguments from the signature and keeps `object_id`:

```rust
#[cgp_impl(new FetchS3Object)]
impl StorageObjectFetcher {
    fn fetch_storage_object(
        &self,
        #[implicit] storage_client: &aws_sdk_s3::Client,
        #[implicit] bucket_id: &str,
        object_id: &str,
    ) -> anyhow::Result<Vec<u8>> {
        // fetch `object_id` from `bucket_id` through `storage_client`
    }
}
```

Callers still write `app.fetch_storage_object(object_id)`. The provider needs two fields from its
context, `storage_client` and `bucket_id`, the second borrowed here as a `&str` from a `String`,
and neither requirement appears in the trait everyone else calls. The context here is an
[environmental context](/docs/reference/glossary#environmental-context), an `app` that carries the
application's settings rather than being the data a method acts on.

## When to use it

**Reach for `#[implicit]` by default whenever a provider needs a value from its own context.** It is the
shortest form, it does not add a declaration, and it uses the same field access a getter would. A getter
trait declared only to read a field therefore adds a name without a benefit.

The default covers more cases than it first appears to. An implicit argument reads a plain `&T` by
reference without a clone, so it suits a large value as well as a small one. When several providers
need the same field, each declares the same implicit argument. That costs nothing, and it keeps every
provider's requirements visible where the provider is written.

A **getter trait** covers the cases an implicit argument cannot reach.

- **The field is on a different type.** An implicit argument reads only from `self`, so a value living on
  a request, a payload, or any other type needs a getter that can be demanded as a bound on *that* type.
  The value does not live on `self` at all.
- **The accessor must be a named trait.** When other code depends on "this context can tell you its
  name" rather than on a field, that dependency needs a trait to point at, importable with
  [`#[uses]`](uses.md) or usable as a [supertrait](/docs/reference/glossary#supertrait).
- **The getter carries a type inferred from the field.** A getter may declare an associated type and
  return it, which keeps the type abstract for callers in a way a concrete argument cannot.

For those, use [`#[cgp_auto_getter]`](../macros/cgp_auto_getter.md), which generates the getter from the
method name. [`#[cgp_getter]`](../macros/cgp_getter.md) is the advanced form. Use it only when the
*field a getter reads* should be chosen per context at wiring time.

## Under the hood

Each marked argument becomes a field bound on the generated implementation and a `let` binding at the
top of the body. From this input:

```rust
#[cgp_fn]
pub fn rectangle_area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
    width * height
}
```

the macro strips the arguments from the trait's method and turns them into
[`HasField`](../traits/field-access/has_field.md) bounds and reads:

```rust
pub trait RectangleArea {
    fn rectangle_area(&self) -> f64;
}

impl<__Context__> RectangleArea for __Context__
where
    Self: HasField<Symbol!("width"), Value = f64>
        + HasField<Symbol!("height"), Value = f64>,
{
    fn rectangle_area(&self) -> f64 {
        let width: f64 = self
            .get_field(PhantomData::<Symbol!("width")>)
            .clone();
        let height: f64 = self
            .get_field(PhantomData::<Symbol!("height")>)
            .clone();

        width * height
    }
}
```

The macro inserts the bindings in argument order, ahead of every original statement, so the names are in
scope for the whole body. [`Symbol!("width")`](../macros/symbol.md) is a [type-level string](/docs/reference/glossary#type-level-string) standing for the
field name. The compiler prints its expanded `Symbol<5, Chars<'w', …>>` form in errors, and
`cargo cgp expand` resugars it back. The context parameter is literally `__Context__`, a reserved name
chosen so it cannot collide with one of yours.

The `&str`, slice, and mutable rows generate a different bound from the `Value = T` equality, and it
reads oddly at first. A `&str` argument bounds the *associated type* instead, so it emits
`HasField<Symbol!("name"), Value: AsRef<str> + 'static>`, and a slice argument does the same, so
`&[u8]` emits `HasField<Symbol!("slice"), Value: AsRef<[u8]> + 'static>`. Any field whose value can be viewed as a
`[u8]` then qualifies, rather than one exact type. And every mutable form swaps the trait as well as the
accessor: `&mut u64` emits `HasFieldMut<Symbol!("counter"), Value = u64>` and reads through
`get_field_mut`.

Inside a [`#[cgp_impl]`](../macros/cgp_impl.md) block the rewrite is the same, except the bounds join
that provider's `where` clause. One addition shows only in a multi-method block: the macro collects the
bounds across *every* method and de-duplicates them, so two methods each taking `#[implicit] name: &str`
add one `HasField<Symbol!("name"), Value = String>` bound rather than two. The macro still emits the
`let` bindings per method, because each body needs its own. Two reads of one field at *different*
field types are not merged, and the conflict they create is under [Common mistakes](#common-mistakes).

## Common mistakes

**The attribute takes no arguments**, and the macro says so rather than ignoring the argument:

```rust
fn area(&self, #[implicit(width)] width: f64) -> f64 { width }
```

```text
error: `#[implicit]` does not take any arguments; write it as a bare `#[implicit]`
```

**The argument must be a plain identifier.** The destructuring pattern on the first line below reports
`Expected an identifier`, and the macro rejects the `mut` binding on the second line with the fix in the
message:

```rust
fn area(&self, #[implicit] (width, height): (f64, f64)) -> f64 { width * height }
fn area(&self, #[implicit] mut width: f64) -> f64 { width += 1.0; width }
```

```text
error: Mutable variables are not allowed in implicit arguments. (Explicitly clone a `&` reference if you
       want a mutable local copy of the value)
```

**A function with implicit arguments must take `self` first**, because there is otherwise no context to
read from:

```rust
fn area(#[implicit] width: f64, #[implicit] height: f64) -> f64 { width * height }
```

```text
error: The first argument of a function with implicit arguments must be `self`
```

**A mutable argument needs a `&mut self` receiver, and must be the only implicit argument.** The `&self`
receiver on the first function below and the extra implicit argument on the second report separately:

```rust
fn bump(&self, #[implicit] counter: &mut u64) { *counter += 1; }
fn bump(&mut self, #[implicit] counter: &mut u64, #[implicit] step: u64) { *counter += step; }
```

```text
error: &mut self is required for mutable field reference `& mut u64`

error: a `&mut` implicit argument must be the only implicit argument, since its mutable
       borrow of the context conflicts with reading any other field
```

**Two methods of one block cannot read a field at two types.** Each method's argument adds its own
field bound, so a `u32` read in one method and a `u64` read in another require the same field to be
both. No context can satisfy that, and the provider fails where it is defined:

```rust
#[cgp_impl(new ReadCount)]
impl Counter {
    fn small(&self, #[implicit] count: u32) -> u32 { count }
    fn big(&self, #[implicit] count: u64) -> u64 { count }
}
```

```text
error[E0284]: type annotations needed: cannot satisfy `<__Context__ as HasField<Symbol<5, Chars<'c', ...>>>>::Value == u32`
```

Reads that differ only in how they borrow do not conflict. A `&str` in one method and a `String` in
another both require a `String` field, so they agree.

## Related constructs

- [`#[cgp_fn]`](../macros/cgp_fn.md) — the usual host, turning a function into a trait.
- [`#[cgp_impl]`](../macros/cgp_impl.md) — the other host, for a component's provider.
- [`#[derive(HasField)]`](../derives/derive_has_field.md) — what a context derives to qualify.
- [`HasField`](../traits/field-access/has_field.md) — the trait the generated bounds are written against.
- [`#[cgp_auto_getter]`](../macros/cgp_auto_getter.md) — the getter form, for the cases above.
- [`#[cgp_getter]`](../macros/cgp_getter.md) — a getter whose source field is chosen by wiring.
- [`#[uses]`](uses.md) — imports a trait rather than a value.
- [`#[use_type]`](use_type.md) — imports a type rather than a value.
- [`Symbol!`](../macros/symbol.md) — the type-level field name the bounds are keyed on.

The ideas behind it:

- [Implicit arguments](/docs/concepts/implicit-arguments) — the idea in full, and why it is the
  default way to reach a context's field.

## Source

- Parsing: [`functions/implicits/parse.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/macros/cgp-macro-core/src/functions/implicits/parse.rs)
- Bounds and bindings: [`types/implicits/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/implicits/)
- Access-mode mapping: [`functions/field/parse.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/macros/cgp-macro-core/src/functions/field/parse.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
