---
title: 'CanBuildWithDefault — widen a struct'
description: 'Build a Rust struct from a smaller one in one call: the fields move over by their names, and every other field gets its default.'
sidebar_label: 'CanBuildWithDefault'
sidebar_position: 6
slug: /reference/traits/optional/can_build_with_default
---

# `CanBuildWithDefault`

`build_with_default` builds a struct from a smaller one, in [Context-Generic Programming
(CGP)](/docs/). The fields move over by their names, and the others get their
[defaults](./index.md):

```rust
use cgp::extra::field::impls::CanBuildWithDefault;
use cgp::prelude::*;

#[derive(CgpData)]
pub struct Point2d {
    pub x: u64,
    pub y: u64,
}

#[derive(CgpData)]
pub struct Point3d {
    pub x: u64,
    pub y: u64,
    pub z: u64,
}

pub fn lift(point: Point2d) -> Point3d {
    Point3d::build_with_default(point)
}
```

`lift` returns a point whose `z` is 0.

## Forms

```rust
pub trait CanBuildWithDefault<Source> {
    fn build_with_default(source: Source) -> Self;
}
```

Import the trait from `cgp::extra::field::impls`. The call does the same as these three, which you
write out when a field has to be set in between:

```rust
Point3d::builder()
    .build_from(point)
    .finalize_with_default()
```

## Errors

**Every field of the source needs a place.** A source with a field that the target lacks fails with
`E0277`, as for [`build_from`](../casts/can_build_from.md). No field is dropped.

**Every other field needs a `Default`.** The `E0277` names the type that lacks it, as in
``the trait bound `Port: Default` is not satisfied``.

Source:
[`build_default.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-field-extra/src/impls/build_default.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
