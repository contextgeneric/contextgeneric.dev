---
title: 'Swap a Storage Backend per Application'
sidebar_label: 'Swap a Storage Backend'
sidebar_position: 3
description: 'A Rust tutorial: a profile-picture lookup that reads from a folder in the app and from memory in tests, each choice wired and checked at compile time.'
---

# Swap a Storage Backend per Application

An application reads its files from disk, and its tests would rather not touch the disk at all.
[Context-Generic Programming](/docs/) (CGP) enables pluggable trait implementations in Rust for such
cases. The application and its test are two types, and each one chooses its implementation at
compile time.

In this tutorial, we will build a working profile-picture lookup, and link out to the details as we
go. By the end, one lookup function will read pictures from a folder in the application and from
memory in a test, and the compiler will check both choices. The tutorial assumes that you know Rust,
including async functions. It assumes no CGP, and the [Hello World tutorial](/docs/tutorials/hello)
is a shorter first look.

## Set up the project

Start a new project with `cargo new profile-pictures`, and add three dependencies to its
`Cargo.toml`: `cgp`, `anyhow` for errors, and `tokio` to read files in async code:

```toml title="Cargo.toml"
[dependencies]
cgp = "0.8.0"
anyhow = "1"
tokio = { version = "1", features = ["fs", "macros", "rt-multi-thread"] }
```

The program fits in `src/main.rs`. We start it with these imports, of which the last one is for CGP:

```rust title="src/main.rs"
use std::collections::HashMap;
use std::path::Path;

use anyhow::anyhow;
use cgp::prelude::*;
```

## The application context

The lookup needs two pieces of data: a table of users, and somewhere to keep their pictures. Each
user may have a picture, stored under an object ID:

```rust
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct UserId(pub u64);

#[derive(Clone)]
pub struct User {
    pub name: String,
    pub profile_picture_object_id: Option<String>,
}
```

`App` is a struct that stands for this application, and CGP calls such a type a **context**. Ours
holds the values that its operations need. A `HashMap` takes the place of a real database, so that
the program runs without a server. `local_dir` names the folder with the pictures:

```rust
#[derive(HasField)]
pub struct App {
    pub database: HashMap<UserId, User>,
    pub local_dir: String,
}
```

The derive `HasField` lets CGP read the fields by their names, which the next step needs.

## Read the application's data with functions

The lookup has two steps: find the user, then load the picture. Each one is a function with
`#[cgp_fn]`. The arguments with `#[implicit]` come from the fields of the application:

```rust
#[cgp_fn]
#[async_trait]
pub async fn get_user(
    &self,
    #[implicit] database: &HashMap<UserId, User>,
    user_id: &UserId,
) -> anyhow::Result<User> {
    database
        .get(user_id)
        .cloned()
        .ok_or_else(|| anyhow!("no user with ID {}", user_id.0))
}

#[cgp_fn]
#[async_trait]
pub async fn fetch_storage_object(
    &self,
    #[implicit] local_dir: &str,
    object_id: &str,
) -> anyhow::Result<Vec<u8>> {
    let data = tokio::fs::read(Path::new(local_dir).join(object_id)).await?;
    Ok(data)
}
```

Callers never pass `database` or `local_dir`. `#[cgp_fn]` makes each function a method of every type
that has the fields, so `App` gets both methods without an `impl` block. An argument can borrow from
its field in another form, as `local_dir` reads a `String` as a `&str`.

Both functions are async. `#[cgp_fn]` generates a public trait for each, and Rust warns about an
`async fn` in such a trait. `#[async_trait]` turns this warning off.

To try the functions, `main` writes a picture into a folder, builds an `App` with one user, and
calls both methods:

```rust
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tokio::fs::create_dir_all("pictures").await?;
    tokio::fs::write("pictures/alice.png", b"not really a PNG").await?;

    let app = App {
        database: HashMap::from([(
            UserId(1),
            User {
                name: "Alice".to_owned(),
                profile_picture_object_id: Some("alice.png".to_owned()),
            },
        )]),
        local_dir: "pictures".to_owned(),
    };

    let user = app.get_user(&UserId(1)).await?;
    let picture = app.fetch_storage_object("alice.png").await?;
    println!("{} has a {}-byte picture", user.name, picture.len());

    Ok(())
}
```

The bytes are not a real image, which is fine, since the program never decodes them:

```text
$ cargo run -q
Alice has a 16-byte picture
```

## Combine the steps

The two steps belong together, so a third function calls both. It names them in `#[uses]`, and calls
them on `self`:

```rust
#[cgp_fn]
#[async_trait]
#[uses(GetUser, FetchStorageObject)]
pub async fn get_user_profile_picture(
    &self,
    user_id: &UserId,
) -> anyhow::Result<Option<Vec<u8>>> {
    let user = self.get_user(user_id).await?;

    match user.profile_picture_object_id {
        Some(object_id) => Ok(Some(self.fetch_storage_object(&object_id).await?)),
        None => Ok(None),
    }
}
```

`GetUser` is the trait that `#[cgp_fn]` generated for `get_user`. The new function asks its caller
for a user ID alone, and a type has the method only if it has the fields of both steps. A type with
a `database` and no `local_dir` still has `get_user`, and does not have `get_user_profile_picture`.

Replace the last lines of `main`, from `let user` onwards, with a call to the combined function:

```rust
    match app.get_user_profile_picture(&UserId(1)).await? {
        Some(picture) => println!("Found a {}-byte picture", picture.len()),
        None => println!("No picture"),
    }

    Ok(())
}
```

```text
$ cargo run -q
Found a 16-byte picture
```

## Add a backend for tests

So far, a picture always comes from the disk. A test of `get_user_profile_picture` should keep its
pictures in memory, and needs a second way to fetch them. But a `#[cgp_fn]` function has only one
implementation.

A CGP **component** can have several. It is a trait with one more attribute, and replaces the
function `fetch_storage_object`:

```rust
#[async_trait]
#[cgp_component(StorageObjectFetcher)]
pub trait CanFetchStorageObject {
    async fn fetch_storage_object(&self, object_id: &str) -> anyhow::Result<Vec<u8>>;
}
```

The program calls `CanFetchStorageObject`, and an implementation is written for
`StorageObjectFetcher`. Each implementation is a **provider**, and gets a name from `#[cgp_impl]`.
`FetchLocalObject` has the body of the old function, and still reads `local_dir` from a field:

```rust
#[cgp_impl(new FetchLocalObject)]
impl StorageObjectFetcher {
    async fn fetch_storage_object(
        &self,
        #[implicit] local_dir: &str,
        object_id: &str,
    ) -> anyhow::Result<Vec<u8>> {
        let data = tokio::fs::read(Path::new(local_dir).join(object_id)).await?;
        Ok(data)
    }
}
```

In the combined function, `#[uses]` now names the new trait. The body stays as it is:

```rust
#[cgp_fn]
#[async_trait]
#[uses(GetUser, CanFetchStorageObject)]
pub async fn get_user_profile_picture(
    &self,
    user_id: &UserId,
) -> anyhow::Result<Option<Vec<u8>>> {
    let user = self.get_user(user_id).await?;

    match user.profile_picture_object_id {
        Some(object_id) => Ok(Some(self.fetch_storage_object(&object_id).await?)),
        None => Ok(None),
    }
}
```

A provider does nothing until a context chooses it. `App` chooses in a table, with the component on
the left and its provider on the right:

```rust
delegate_components! {
    App {
        StorageObjectFetcherComponent: FetchLocalObject,
    }
}
```

`#[cgp_component]` generated the name `StorageObjectFetcherComponent` for the component. Rust reads
the table while it compiles the program, so `app.fetch_storage_object(..)` is a direct call to
`FetchLocalObject`. `cargo run` prints the same line as before.

Now for the test. Its context, `TestApp`, has the same `database`, and a map of `objects` in place
of the folder. A second provider reads this map, and `TestApp` chooses it in a table of its own. All
of this goes into a test module at the end of `src/main.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[derive(HasField)]
    pub struct TestApp {
        pub database: HashMap<UserId, User>,
        pub objects: HashMap<String, Vec<u8>>,
    }

    #[cgp_impl(new FetchMemoryObject)]
    impl StorageObjectFetcher {
        async fn fetch_storage_object(
            &self,
            #[implicit] objects: &HashMap<String, Vec<u8>>,
            object_id: &str,
        ) -> anyhow::Result<Vec<u8>> {
            objects
                .get(object_id)
                .cloned()
                .ok_or_else(|| anyhow!("no object named {object_id}"))
        }
    }

    delegate_components! {
        TestApp {
            StorageObjectFetcherComponent: FetchMemoryObject,
        }
    }

    #[tokio::test]
    async fn fetches_the_picture_from_memory() -> anyhow::Result<()> {
        let app = TestApp {
            database: HashMap::from([(
                UserId(1),
                User {
                    name: "Alice".to_owned(),
                    profile_picture_object_id: Some("alice.png".to_owned()),
                },
            )]),
            objects: HashMap::from([("alice.png".to_owned(), b"fake image".to_vec())]),
        };

        let picture = app.get_user_profile_picture(&UserId(1)).await?;
        assert_eq!(picture, Some(b"fake image".to_vec()));

        Ok(())
    }
}
```

`cargo test` passes, without touching the disk. The same `get_user_profile_picture` read a folder in
the application, and a map in the test. Each context chose its backend in one line of its table.

A third backend would take one more provider, and an entry in the table of the context that uses it.
The [Overview](/docs/overview) has providers for Amazon S3 and Google Cloud Storage, for a
synchronous version of this component.

## Check the wiring

Wiring is lazy: an entry in the table does not check that the context has what the provider needs.
Rust finds out when something uses the component, and reports a missing field there, which may be
far from the table. `check_components!` uses the component right beside the table. Add one for each
context, that of `TestApp` inside the test module:

```rust
check_components! {
    App {
        StorageObjectFetcherComponent,
    }
}
```

```rust
    check_components! {
        TestApp {
            StorageObjectFetcherComponent,
        }
    }
```

To see what the check finds, delete the field `local_dir` from `App`, and the line in `main` that
sets it. `FetchLocalObject` still needs the field, so `cargo check` fails at the check. The message
is long, and spells the name of the field letter by letter. Shortened, it starts like this:

```text
error[E0277]: the trait bound `App: CanUseComponent<StorageObjectFetcherComponent>` is not satisfied
...
help: the trait `HasField<Symbol<9, Chars<'l', Chars<'o', Chars<'c', Chars<_, Chars<'l', Chars<'_', Chars<'d', Chars<'i', cgp::macro_prelude::Chars<'r', Nil>>>>>>>>>>>` is not implemented for `App`
```

[`cargo cgp check`](/docs/tooling/cargo-cgp/check) names the field directly. It is a tool that you
[install](/docs/tooling/cargo-cgp/installation) once, and run in place of `cargo check`. The
compiler reports our mistake a second time at the call in `main`, and the tool reports it once. This
is its output, without the source lines:

```text
error[E0277]: [CGP-E001] missing field `local_dir` on `App`
   = note: root cause: [CGP-E110] missing field `local_dir` on `App`
           this is required through the dependency chain:
             [CGP-E104] trait impl `GetUserProfilePicture` for `App`
             └─ [CGP-E101] consumer trait impl `CanFetchStorageObject` for context `App`
               └─ [CGP-E102] provider trait impl `StorageObjectFetcher` with context `App` for provider `FetchLocalObject`
                 └─ [CGP-E110] missing field `local_dir` on `App`
   = help: add the field `local_dir` to `App`
```

After the field, the report gives the chain of requirements that led to it. `cargo cgp check` leads
with the root cause for the classes it recognizes. Put the field back, and both checks pass.

## Where to go next

- **Handle errors, and log:** [Handle Errors and Log](/docs/tutorials/errors-and-logging) raises
  errors with their causes, in functions that do not name `anyhow`.
- **Choose when the program starts:** [Choose an Implementation from a Configuration
  File](/docs/tutorials/configuration-file) lets a file pick the provider of one application.
- **See how each construct is built:** the [area-calculation
  tutorials](/docs/tutorials/area-calculation) derive functions, components, providers, and wiring
  from plain Rust, and end with a longer look at checking.
- **Understand the mechanism:** [Consumer and provider
  traits](/docs/concepts/consumer-and-provider-traits) explains how a call reaches the chosen
  provider.
- **Write generic code over structs and enums:** [Extensible
  records](/docs/concepts/extensible-records) and [Extensible
  variants](/docs/concepts/extensible-variants) are for authors of libraries, whose code works over
  any type's fields or variants.

---

*This page was written by an AI agent from the CGP knowledge base. Its examples were verified by
compiling them. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
