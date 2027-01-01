---
title: '#[cgp_auto_dispatch] — a trait for enums'
description: 'Implement a plain Rust trait for every enum whose payload types already have it, without a match or any CGP wiring.'
sidebar_label: '#[cgp_auto_dispatch]'
sidebar_position: 3
slug: /reference/macros/cgp_auto_dispatch
---

# `#[cgp_auto_dispatch]`

`#[cgp_auto_dispatch]` implements a trait for every enum whose payload types implement it. Of the
constructs for [enum dispatch](./index.md) in [Context-Generic Programming (CGP)](/docs/), it is the
one without wiring.

```rust
#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}

#[derive(CgpData)]
pub enum AnyShape {
    Circle(Circle),
    Rectangle(Rectangle),
}
```

With an impl of `HasArea` for `Circle` and one for `Rectangle`, `shape.area()` works on an
`AnyShape`, and on any other enum of these two types.

## Forms

The attribute stands on a trait, and takes no arguments. The trait stays as you write it:

```rust
use core::fmt::Display;

#[cgp_auto_dispatch]
pub trait CanDescribe {
    type Unit: Display;

    fn unit(&self) -> Self::Unit;

    fn scale(&mut self, factor: f64);

    fn describe<Label: Display>(&self, label: Label) -> String;
}
```

- **Receiver:** each method takes `self`, `&self`, or `&mut self`. A method without one has no value
  to choose by, so declare it on a trait of its own.
- **Methods** can have further arguments, generic parameters, a default body, and `async`. The trait
  needs at least one.
- **The trait** can have generic parameters and a `where` clause. The enum needs each supertrait as
  well, for example by `#[cgp_auto_dispatch]` on that trait too.
- **An associated type** has to be the same for every payload. It can have bounds, and no parameters
  of its own. Write a bound on it in its place, as `type Unit: Copy;`, and not as
  `where Self::Unit: Copy`.
- **`Self`** stands only in the receiver, in the trait's own types, and in `where Self: Sized`. The
  macro refuses `other: &Self`, `-> Self`, and a supertrait's type such as `Self::Error`.
- **An associated const** is refused.

An enum can hold another such enum, and can hold itself in a `Box` with an impl for that box.

## Expansion

The macro adds an impl for every type whose variants it can go through:

```rust
impl<__Variants__> HasArea for __Variants__
where
    __Variants__: HasFields + HasExtractorRef,
    for<'__a__> <__Variants__ as HasFields>::Fields: __CgpDispatchWalk__HasArea__area<
        '__a__,
        <__Variants__ as HasExtractorRef>::ExtractorRef<'__a__>,
    >,
{
    fn area(&self) -> f64 {
        <<__Variants__ as HasFields>::Fields as __CgpDispatchWalk__HasArea__area<
            '_,
            _,
        >>::dispatch(HasExtractorRef::extractor_ref(self))
    }
}
```

`__CgpDispatchWalk__HasArea__area` is a hidden trait for the method. It tries one variant after the
other, as [that of `#[derive_dispatch]`](./derive_dispatch.md#expansion) does, and calls
`<__Value__ as HasArea>::area(__value__)` on the payload that it finds.

## Errors

**A payload without the trait.** The error stands at the call, and not at the enum. When `Rectangle`
has no impl, `shape.area()` fails with this message:

```text
error[E0599]: the method `area` exists for enum `AnyShape`, but its trait bounds were not satisfied
```

A call by path, as `HasArea::area(&shape)`, says that `Rectangle: HasFields` is not satisfied. Do
not add that derive. Implement `HasArea` for `Rectangle`, as [`cargo cgp
check`](/docs/tooling/cargo-cgp/check) says:

```text
error[E0599]: [CGP-E003] the payload `Rectangle` of the variant `Rectangle` does not implement `HasArea`
```

**An impl for the enum itself** fails with `E0119`, because the generated one already covers it. An
enum that needs code of its own is a case for a component with
[`#[derive_dispatch]`](./derive_dispatch.md).

**A payload from another crate.** An impl for `String` or `u64` fails as well:

```text
error[E0119]: conflicting implementations of trait `HasLength` for type `String`
```

A later version of the other crate could implement `HasFields` for its type. The generated impl
would then cover that type as well. The same holds for `Nil`, the payload of a variant without
fields. Give these variants a struct of your own:

```rust
#[derive(CgpData)]
pub enum Input {
    Text(Text),
    Empty(Empty),
}

pub struct Text(pub String);
pub struct Empty;
```

**An enum that borrows** compiles, and fails at a call through `&self` with `E0521` or `E0597`,
unless its data is `'static`. Take `self` by value, or borrow it for a lifetime of the trait:

```rust
#[cgp_auto_dispatch]
pub trait HasLabel<'a> {
    fn label(&'a self) -> String;
}
```

**Return types, and open bugs.** `-> Cow<str>` needs its lifetime, and `-> impl Iterator` a box, [as
with `#[derive_dispatch]`](./derive_dispatch.md#errors). Three bugs are also the same: a bound on
the receiver's lifetime in the parameter list, `+ Send` on a returned future, and an `async fn` that
returns a borrow of an associated type. The future of an `async fn` that returns any borrow of its
payload is not `Send`. `#[cfg]` on a method or an argument is not supported. Put
the method into a trait of its own, with the condition on that trait.

Source:
[`cgp_auto_dispatch/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/cgp_auto_dispatch)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
