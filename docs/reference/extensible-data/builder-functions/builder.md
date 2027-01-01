---
title: '#[builder] — a function fills a field'
description: 'Turn a CGP function into a step that fills a field of a struct under construction: targets, receivers, errors, and what a step can insert.'
sidebar_label: '#[builder]'
sidebar_position: 1
slug: /reference/attributes/builder
---

# `#[builder]`

`#[builder]` adds a method that runs a function and puts its result into a field of an unfinished
struct. In [Context-Generic Programming (CGP)](/docs/), it is the attribute that makes a [builder
function](./index.md).

```rust
use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
use cgp::prelude::*;

#[cgp_fn]
#[builder(address => build_address)]
pub fn format_address(&self, #[implicit] host: &str, port: u16) -> String {
    format!("{host}:{port}")
}

#[derive(CgpData)]
pub struct Server {
    pub host: String,
    pub address: String,
}

pub fn build_server() -> Server {
    Server::builder()
        .build_field(PhantomData::<Symbol!("host")>, "localhost".to_owned())
        .build_address(8080)
        .finalize_build()
}
```

`build_address` reads the `host` that is already set, and takes the port as its argument. The
function itself stays as it is, and `server.format_address(80)` works on a finished `Server`.

## Forms

The attribute stands below [`#[cgp_fn]`](../../functions/cgp_fn.md), or on a `pub` function of a
[CGP module](../../functions/cgp_module.md). It names what the function fills, and the new method. A
function can have one.

The step is a trait with the method's name in PascalCase, here `BuildAddress`. Choose a method name
whose trait does not collide with another item, or hide a trait of Rust: `=> send` gives a trait
`Send`. The method also needs another name than the function.

### The target

| Target | What the function returns |
| --- | --- |
| `config => build_config` | The value of the field `config` |
| `0 => build_first` | The value of the first field of a tuple struct |
| `.. => build_storage` | A struct, each of whose fields goes to the field of the same name |

The struct for `..` derives `CgpData` too:

```rust
#[derive(CgpData)]
pub struct Storage {
    pub database: Database,
    pub cache: Cache,
}

#[cgp_fn]
#[builder(.. => build_storage)]
pub fn open_storage(&self, #[implicit] config: &Config) -> Storage {
    Storage {
        database: Database { url: format!("db://{}", config.name) },
        cache: Cache { capacity: 16 },
    }
}
```

### The receiver

- **`&self` or `&mut self`:** the method takes the unfinished struct and returns it with the new
  field. `self` by value is refused.
- **No receiver:** the method starts a build, and is called on the struct's type, as
  `App::init_config(text)`. An implicit argument then names [the argument that it is read
  from](../../fields/implicit.md):

  ```rust
  #[cgp_fn]
  #[builder(host => init_host)]
  pub fn read_host(settings: &Settings, #[implicit(in settings)] host: &str) -> String {
      host.to_owned()
  }
  ```

### The return type

The method keeps the form in which the function returns its value:

| Function | Method |
| --- | --- |
| `fn f(&self, args) -> T` | `fn build_f(self, args) -> Self::Output` |
| `fn f(&self, args) -> Result<T, E>` | `fn build_f(self, args) -> Result<Self::Output, E>` |
| `async fn f(&self, args) -> T` | `async fn build_f(self, args) -> Self::Output` |
| `fn f(args) -> T` | `fn init_f(args) -> Self::Output` |

`Output` is the struct with the new field. `Result` needs both of its arguments, so
`anyhow::Result<T>` is refused. Write `Result<T, Error>` with
[`#[handle_error]`](../../error-handling/handle_error.md).

### What a step can insert

- **A value that does not borrow from `self`.** A borrow of another argument needs a named lifetime,
  as `fn first_line<'a>(&self, text: &'a str) -> &'a str`.
- **A type of a [CGP module](../../functions/cgp_module.md),** such as `Price`, whose fields have
  types that the context chooses. A type that mentions `Self` works only without a receiver.
- **Not a field that the function reads itself.** The field would have to be set and missing at
  once.

In a module, all functions share their needs. A step therefore needs the fields that *any* function
of its module reads. Put steps that read each other's fields into modules of their own, or write
them with `#[cgp_fn]`. The type of the value can name the parameters of
[`#[generics]`](../../functions/generics.md), and not those of a single function.

## Expansion

The attribute adds a trait and an impl to those of `#[cgp_fn]`:

```rust
pub trait BuildAddress: IsFieldBuilderStep<Symbol!("address")> {
    type Output;

    fn build_address(self, __arg0__: u16) -> Self::Output;
}

impl<__Context__, __Output__> BuildAddress for __Context__
where
    __Context__: FormatAddress,
    __Context__: BuildField<Symbol!("address"), Value = String, Output = __Output__>,
{
    type Output = __Output__;

    fn build_address(self, __arg0__: u16) -> Self::Output {
        let __context__ = self;
        let __value__ = <__Context__ as FormatAddress>::format_address(
            &__context__,
            __arg0__,
        );
        <__Context__ as BuildField<
            Symbol!("address"),
        >>::build_field(__context__, ::core::marker::PhantomData, __value__)
    }
}
```

`__Context__` is the unfinished struct. The bound `BuildField` holds while the field `address` is
missing. A step with `..` has `CanBuildFrom` in its place, and one without a receiver starts from
`HasBuilder::builder()`.

`IsFieldBuilderStep<Tag>` and its sibling `IsRecordBuilderStep<Record>` mark a step for tools. They
are in `cgp::core::field::traits`, hold for every type, and ask for nothing.

The step repeats the types of `#[use_type]` and the bounds of
[`#[extend_where]`](../../dependencies/extend_where.md). It does not know a type that a trait of
`#[extend]` declares, so import that type with `#[use_type]`.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html), the argument
of the attribute is:

```text
BuilderArgs   -> BuilderTarget `=>` IDENTIFIER

BuilderTarget -> IDENTIFIER | INTEGER_LITERAL | `..`
```

## Errors

**A step that comes too early.** With the functions of the [overview](./index.md#example),
`App::builder().build_database()` fails, because `config` is not set yet. Rust names the function,
and not the field:

```text
error[E0599]: the method `build_database` exists for struct `__PartialApp<IsNothing, IsNothing>`, but its trait bounds were not satisfied
```

Each `IsNothing` stands for a missing field, in the order of the struct.
[`cargo cgp check`](/docs/tooling/cargo-cgp/check) names the field and the step that sets it:

```text
error[E0599]: [CGP-E051] field `config` of `App` is not set
```

**A field whose own type is a `Result`.** A step for `outcome: Result<u8, String>` takes the `u8`
out, and fails at each call. Give the type an alias, so that the macro does not read it as a
`Result`:

```rust
pub type Outcome = Result<u8, String>;

#[cgp_fn]
#[builder(outcome => build_outcome)]
pub fn last_outcome(&self) -> Outcome {
    Err("not run yet".to_owned())
}
```

**Open bugs:**

- A function that changes a field through `#[implicit] log: &mut Vec<u8>` works on the finished
  struct, and not as a step. Change the field after `finalize_build`.
- A `Result` in parentheses, or from a `$t:ty` of `macro_rules!`, counts as a plain value. Write
  `Result<$t, String>` with the fragment inside.

Source:
[`builder_items.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/macros/cgp-macro-core/src/types/cgp_fn/builder_items.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
