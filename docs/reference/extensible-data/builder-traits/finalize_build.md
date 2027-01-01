---
title: 'FinalizeBuild — finish a struct'
description: 'Turn an unfinished Rust struct into the finished one once every field is set, and how to ask for a complete value in the bound of a generic function.'
sidebar_label: 'FinalizeBuild'
sidebar_position: 6
slug: /reference/traits/builder/finalize_build
---

# `FinalizeBuild`

`finalize_build` ends the [build of a struct](./index.md) and returns it, in [Context-Generic
Programming (CGP)](/docs/). Only a value with every field set has the method:

```rust
use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
use cgp::prelude::*;

#[derive(BuildField)]
pub struct Person {
    pub first_name: String,
    pub last_name: String,
}

pub fn finish_all<Partial>(partials: Vec<Partial>) -> Vec<Partial::Target>
where
    Partial: FinalizeBuild,
{
    partials.into_iter().map(Partial::finalize_build).collect()
}

pub fn family(first_names: Vec<String>, last_name: &str) -> Vec<Person> {
    let partials = first_names.into_iter().map(|first_name| {
        Person::builder()
            .build_field(PhantomData::<Symbol!("first_name")>, first_name)
            .build_field(PhantomData::<Symbol!("last_name")>, last_name.to_owned())
    });

    finish_all(partials.collect())
}
```

## Forms

```rust
pub trait FinalizeBuild: PartialData {
    fn finalize_build(self) -> Self::Target;
}
```

Import the trait from `cgp::core::field::traits`.
[`#[derive(BuildField)]`](../shapes/derive_build_field.md) writes one impl, for the state in which
every field is `IsPresent`. `Target` is the finished struct, and comes from
[`PartialData`](./partial_data.md).

When a field may be missing, end the build in another way:

| The missing field is | Use |
| --- | --- |
| A mistake in the code | `finalize_build` |
| A mistake in the input of the program | [`finalize_optional`](../optional-fields/finalize_optional.md) |
| No mistake, and gets a default | [`finalize_with_default`](../optional-fields/can_finalize_with_default.md) |

## Errors

**A field that is not set** gives an `E0599`, which says that the method does not exist. The state
`IsNothing` in the type marks the field:

```text
method not found in `__PartialPerson<IsPresent, IsNothing>`
```

[`cargo cgp check`](/docs/tooling/cargo-cgp/check) says ``field `last_name` of `Person` is not
set``.

Source:
[`build_field.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/build_field.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
