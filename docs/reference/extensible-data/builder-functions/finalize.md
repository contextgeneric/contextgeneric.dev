---
title: '#[finalize] — the finished struct'
description: 'Let a CGP builder function return the finished struct in place of an unfinished one: the return types and the body.'
sidebar_label: '#[finalize]'
sidebar_position: 4
slug: /reference/attributes/finalize
---

# `#[finalize]`

`#[finalize]` lets a [`#[cgp_builder]`](./cgp_builder.md) function return the finished struct. With
it, a [builder function](./index.md) of [Context-Generic Programming (CGP)](/docs/) can build a
whole application in one call.

```rust
#[cgp_builder]
#[finalize]
#[use_type(HasErrorType.Error)]
#[use_builder(InitConfig, BuildDatabase, BuildCache)]
pub fn load_app(name: &str, cache_size: &str) -> Result<Self, Error> {
    Ok(Self::init_config(name, cache_size)?.build_database().build_cache())
}
```

`App::load_app("main", "4")?` is an `App`, and not a struct that still needs `.finalize_build()`.

## Forms

The attribute takes no arguments, and stands only beside `#[cgp_builder]`. The return type says what
is finished:

| The function | Return type | It finishes |
| --- | --- | --- |
| Has no receiver | `Self` | The type that it is called on |
| Takes `self` | `Self::Target` | The struct that is under construction |
| Either | A type, such as `App` | That type alone |

Each can stand in a `Result`. A function that takes `self` looks like this:

```rust
#[cgp_builder]
#[finalize]
#[use_builder(BuildDatabase, BuildCache)]
pub fn finish(self) -> Self::Target {
    self.build_database().build_cache()
}
```

The body ends with the last step, also where it uses `return`. The macro calls `finalize_build`, and
a call in the body fails with `E0308`. The last step of
[`#[use_builder]`](./use_builder.md) needs no name.

The function ends a chain, so no other chain can contain it. Put steps that two functions share into
one without `#[finalize]`.

## Expansion

The macro adds the bound that every field is set, and runs the body in a closure:

```rust
impl<__Context__, __Chain0Step0__, __Last__> Finish for __Context__
where
    Self: BuildDatabase<Output = __Chain0Step0__>,
    __Chain0Step0__: BuildCache<Output = __Last__>,
    Self: PartialData,
    __Last__: FinalizeBuild<Target = <Self as PartialData>::Target>,
{
    type Output = <Self as PartialData>::Target;

    fn finish(self) -> Self::Output {
        let __built__: __Last__ = (move || -> __Last__ {
            self.build_database().build_cache()
        })();
        <__Last__ as FinalizeBuild>::finalize_build(__built__)
    }
}
```

In an `async fn`, the body runs in an `async move` block.

## Errors

**`Self` in a function that takes `self`** is the unfinished struct. `fn finish(self) -> Self`
compiles, and each call fails with an `E0599`. Write `Self::Target`.

**Open bug:** `Self::Target` is understood only as the whole return type or in `Result<.., E>`. In
another type, as `Option<Self::Target>`, it fails with `E0220`.

Source:
[`item.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/macros/cgp-macro-core/src/types/cgp_builder/item.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
