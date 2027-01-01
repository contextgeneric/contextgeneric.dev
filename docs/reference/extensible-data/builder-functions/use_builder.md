---
title: '#[use_builder] — the steps of a chain'
description: 'List the builder steps that a CGP function calls, name the unfinished struct after a step, and declare several chains.'
sidebar_label: '#[use_builder]'
sidebar_position: 3
slug: /reference/attributes/use_builder
---

# `#[use_builder]`

`#[use_builder]` lists the steps that a [`#[cgp_builder]`](./cgp_builder.md) function calls. It is
part of the [builder functions](./index.md) of [Context-Generic Programming (CGP)](/docs/).

```rust
#[cgp_builder]
#[use_type(HasErrorType.Error)]
#[use_builder(InitConfig => WithConfig, BuildDatabase => WithDatabase)]
pub fn init_with_database(name: &str) -> Result<WithDatabase, Error> {
    let with_config: WithConfig = Self::init_config(name, "4")?;

    Ok(with_config.build_database())
}
```

`WithConfig` and `WithDatabase` are names for the application after each step. The function uses
them as types, because it does not know which application it builds.

## Forms

Each entry is the trait of a step, in the order of the calls. Such a trait comes from
[`#[builder]`](./builder.md) or from another `#[cgp_builder]`. Give a generic step its arguments, as
`BuildLabel<T> => Labeled`.

- **`=> Name` is optional,** and only the last step needs one, for the return type. With
  [`#[finalize]`](./finalize.md), the last step needs none either.
- **Choose a name of its own for each step.** It hides a type of the same name in the function, so
  do not call it `Config` when the body uses the type `Config`.

### Several chains

A function with branches has one attribute for each chain:

```rust
#[cgp_builder]
#[use_builder(BuildDatabase, BuildCache => Built)]
#[use_builder(BuildCache, BuildDatabase => Built)]
pub fn build_in_either_order(self, database_first: bool) -> Built {
    if database_first {
        self.build_database().build_cache()
    } else {
        self.build_cache().build_database()
    }
}
```

These rules hold for the chains together:

- **They set the same fields,** in any order. The type of an unfinished struct says which fields it
  has, so chains with different fields cannot end at one type.
- **They end at the same name,** or none of them names its last step.
- **They all count.** An application needs the fields and the wiring of each chain, also of one that
  a run never takes.
- **A step that two chains share at their start has one name.** With two names, the function fails
  with `E0284`, `type annotations needed`. Write the step's path in the same way in both.

## Expansion

Each entry becomes a bound, and each name a parameter of the impl, as the [expansion of
`#[cgp_builder]`](./cgp_builder.md#expansion) shows. A step without a name gets one such as
`__Chain0Step0__`, which can appear in an error.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html), the argument
of the attribute is:

```text
UseBuilderArgs -> UseBuilderStep ( `,` UseBuilderStep )* `,`?

UseBuilderStep -> TypePath ( `=>` IDENTIFIER )?
```

## Errors

**Chains that no call can meet.** The macro sees the names of the steps, and not the fields that
they set. This function compiles:

```rust
#[cgp_builder]
#[use_builder(BuildConfig => Built)]
#[use_builder(BuildConfig, BuildDatabase => Built)]
pub fn build_some(self, name: &str) -> Built {
    self.build_config(name)
}
```

Every call of it then fails, with notes that do not explain the cause:

```text
error[E0599]: the method `build_some` exists for struct `__PartialApp<IsNothing, IsNothing>`, but its trait bounds were not satisfied
```

One chain ends without the database, and the other one with it. Look for one of these mistakes:

| Mistake | Example |
| --- | --- |
| Chains with different fields | `BuildDatabase => Built` beside `BuildCache => Built` |
| A last step from which another chain goes on | The function above |
| One name for two steps of a chain | `BuildDatabase => Built, BuildCache => Built` |
| A step without a receiver in a function with `self` | `InitConfig => Built` |

A call through the trait, as `BuildSome::build_some(App::builder(), "main")`, gives an error that
names the two records that should be one.

Source:
[`chains.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/macros/cgp-macro-core/src/types/cgp_builder/chains.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
