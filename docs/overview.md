---
title: 'Overview of the features, with examples'
sidebar_label: 'Overview'
sidebar_position: 3
description: 'A tour of Context-Generic Programming in Rust examples: choose implementations, check them, handle errors, log, and pick a provider at runtime.'
---

# Overview

An application fetches its files from Amazon S3, and its tests should read them from a folder. The
rest of the code should be the same in both cases. [Context-Generic Programming](/docs/) (CGP) is a
language extension for Rust, with pluggable trait implementations at compile-time. This page shows
what that choice looks like, and what else you can build on it.

If you are new to CGP, you can begin with its simplest form under [*Still Ordinary
Rust*](#still-ordinary-rust), or run a program with the [Quickstart](/docs/quickstart).

The examples are parts of programs that compile. They leave out imports, supporting definitions, and
the requests to the storage services. The first ones follow an application that fetches pictures
from object storage. Their methods are synchronous to keep them short. A real storage client would
be async, as [Swap a Storage Backend per Application](/docs/tutorials/storage-backend) shows.

## Key features

### One Interface, Many Implementations

Suppose that one application stores its pictures in Amazon S3, another one in Google Cloud Storage,
and that tests read them from a folder. In plain Rust, each application type can implement a trait
for this, but then the S3 code belongs to that one type. To share it, you could write a blanket
implementation for every type with an S3 client, and another for every type with a Google Cloud
client. Rust rejects that pair, because one type could have both clients.

With CGP, each implementation gets a type of its own, called a **provider**. The providers are
different types, so their implementations do not overlap. Here is the interface, defined as a CGP
**component**, and the provider that fetches from S3:

```rust
#[cgp_component(StorageObjectFetcher)]
pub trait CanFetchStorageObject {
    fn fetch_storage_object(&self, object_id: &str) -> anyhow::Result<Vec<u8>>;
}

#[cgp_impl(new FetchS3Object)]
impl StorageObjectFetcher {
    fn fetch_storage_object(
        &self,
        #[implicit] storage_client: &aws_sdk_s3::Client,
        #[implicit] bucket_id: &str,
        object_id: &str,
    ) -> anyhow::Result<Vec<u8>> {
        // Fetch the object from Amazon S3.
    }
}
```

Callers use the trait `CanFetchStorageObject`. `#[cgp_component]` generates a second one,
`StorageObjectFetcher`, for the providers to implement. The `#[implicit]` arguments come from the
fields of the type that uses the provider, so a caller passes only the object's ID.

Two more providers have the same form. `FetchGCloudObject` reads a Google Cloud client from the
field `storage_client`, and `FetchLocalObject` a folder from `local_dir`. Each application type,
which CGP calls a **context**, then chooses one provider in its **wiring**:

```rust
delegate_components! {
    App {
        StorageObjectFetcherComponent: FetchS3Object,
    }
}

delegate_components! {
    GCloudApp {
        StorageObjectFetcherComponent: FetchGCloudObject,
    }
}

delegate_components! {
    TestApp {
        StorageObjectFetcherComponent: FetchLocalObject,
    }
}
```

Code that calls `fetch_storage_object` is the same for all three. [Bypassing
coherence](/docs/concepts/coherence) explains why Rust rejects the blanket implementations and
accepts the providers. [Consumer and provider traits](/docs/concepts/consumer-and-provider-traits)
shows how a call reaches the chosen provider.

### Zero-Cost Abstraction

The compiler reads the wiring while it compiles the program, and turns each call into a direct one.
For `App`, the table above amounts to this implementation, which you could also write by hand:

```rust
impl CanFetchStorageObject for App {
    fn fetch_storage_object(&self, object_id: &str) -> anyhow::Result<Vec<u8>> {
        <FetchS3Object as StorageObjectFetcher<App>>::fetch_storage_object(self, object_id)
    }
}
```

The call names the provider, and passes the application to it. The running program has no registry
to search and no virtual method table, and it never creates a value of `FetchS3Object`. The work
inside the provider, such as the request to S3, keeps its usual cost.

[`cargo cgp expand`](/docs/tooling/cargo-cgp/expand) prints the code that the macros generate. For a
comparison with `dyn Trait`, see [Dynamic dispatch](/docs/comparisons/dynamic-dispatch).

### Type-Safe Wiring

A provider works only if its context has the fields and traits that it uses. `FetchS3Object` needs a
field `bucket_id`, and this context lacks it. `check_components!` makes the compiler check this, and
the build fails:

```rust
#[derive(HasField)]
pub struct App {
    pub storage_client: aws_sdk_s3::Client,
}

delegate_components! {
    App {
        StorageObjectFetcherComponent: FetchS3Object,
    }
}

check_components! {
    App {
        StorageObjectFetcherComponent,
    }
}
```

[cargo-cgp](/docs/tooling/cargo-cgp), CGP's error toolchain, names the missing field first, and then
who needs it. This is its report, without the source lines:

```text
error[E0277]: [CGP-E001] missing field `bucket_id` on `App`
   = note: root cause: [CGP-E110] missing field `bucket_id` on `App`
           this is required through the dependency chain:
             [CGP-E101] consumer trait impl `CanFetchStorageObject` for context `App`
             └─ [CGP-E102] provider trait impl `StorageObjectFetcher` with context `App` for provider `FetchS3Object`
               └─ [CGP-E110] missing field `bucket_id` on `App`
   = help: add the field `bucket_id` to `App`
```

A table alone is not checked until something uses the component, so check each context where you
write its table. For a simple one,
[`delegate_and_check_components!`](/docs/reference/macros/delegate_and_check_components) does both
in one step.

`cargo cgp check` leads with the root cause for the classes it recognizes. [Checking your
wiring](/docs/concepts/check-traits) explains the checks, and the [checking
tutorial](/docs/tutorials/area-calculation/checking) repairs a wrong table. [Dependency
injection](/docs/comparisons/dependency-injection) compares wiring with a container.

### Abstract Over Every Dependency

The component so far returns an `anyhow::Result`, which fixes the error type for every application.
A function that logs with `tracing` fixes the logging library in the same way. In CGP, a function
can leave both to its context. This one parses a port, with two attributes that provide its calls:

```rust
#[cgp_fn]
#[handle_error]
#[handle_log]
pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    if raw.is_empty() {
        return Err(raise_error!("no port given"));
    }

    let port = raw
        .parse::<u16>()
        .raise_and_wrap_error::<ParseIntError>("invalid port {raw:?}")?;

    log_info!(port = port; "parsed the port");
    Ok(port)
}
```

It reads like code for `anyhow` and `tracing`, and names neither. `Error` stands for the error type
of the context. An application names both libraries in its wiring, in one entry each:

```rust
pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.core.log: LogToTracingComponents,
    }
}
```

`App.parse_port("80a")` then returns an `anyhow::Error`. Another application can name other
libraries, or an error type of its own, for the same function. The tutorial [Handle Errors and
Log](/docs/tutorials/errors-and-logging) builds a program in this way. [Modular error
handling](/docs/concepts/modular-error-handling) and [Modular
logging](/docs/concepts/modular-logging) show the choice between libraries.

Other dependencies work the same way, such as an async runtime. A core library can also stay
`no_std`, as long as the providers chosen for it are `no_std` too.

### Still Ordinary Rust

CGP is a library on stable Rust, and its simplest form needs neither providers nor wiring. It is a
function whose `#[implicit]` arguments come from the fields of the context:

```rust
#[cgp_fn]
pub fn get_user(
    &self,
    #[implicit] database: &PgPool,
    user_id: &UserId,
) -> anyhow::Result<User> {
    // Query `database` for the user row.
}
```

Any type with a `PgPool` in a field `database` now has the method `get_user`. Behind it is a trait
with a [blanket implementation](/docs/reference/glossary#blanket-implementation), which `#[cgp_fn]`
writes.

Providers stay close to ordinary Rust as well. They use the familiar `impl` syntax, and the trait
that callers use is an ordinary trait. The implementation by hand under *Zero-Cost Abstraction* is
therefore a valid choice too, and you can adopt CGP one trait at a time. [Implicit
arguments](/docs/concepts/implicit-arguments) explains the field reads, and [Modularity
Hierarchy](/docs/concepts/modularity-hierarchy) helps you judge how much of CGP a problem needs.

## Beyond choosing implementations

The features above choose implementations for a whole application, while it is compiled. The next
four cover other parts of a program.

### A provider from a configuration file

Sometimes one program has to work with either of two implementations, and a file says which. The
component then gets the attribute `#[derive_dyn]`, and the application holds the chosen provider in
a field:

```rust
#[cgp_component(Notifier)]
#[derive_dyn]
#[use_type(HasErrorType.Error)]
pub trait CanNotify {
    fn notify(&self, recipient: &str, message: &str) -> Result<String, Error>;
}

#[derive(HasField)]
pub struct App {
    pub smtp_relay: String,
    pub slack_channel: String,
    pub notifier: Arc<dyn DynNotifier<App> + Send + Sync>,
}

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        NotifierComponent: UseDyn<Symbol!("notifier")>,
    }
}
```

Each call of `app.notify(..)` goes to the provider in the field `notifier`, through a virtual method
table. The providers are written as before, and a test can put a value of its own into the field.
[Choosing a provider at runtime](/docs/concepts/runtime-choice) explains the design, and a
[tutorial](/docs/tutorials/configuration-file) builds the program with its file.

### An application built from functions

A constructor that sets up every part of an application grows with each part. With `#[builder]`, one
function sets up one field, and reads the fields that it needs:

```rust
#[cgp_fn]
#[builder(cache => build_cache)]
pub fn open_cache(&self, #[implicit] config: &Config) -> Cache {
    Cache {
        capacity: config.cache_size,
    }
}
```

A chain of such steps builds the application, or another one with some of the same fields:

```rust
let app = App::init_config(name, cache_size)?
    .build_database()
    .build_cache()
    .finalize_build();
```

`init_config` starts the chain, which compiles only if it sets every field, each one after the
fields that it reads. [Application builders](/docs/concepts/application-builders) has the other
steps.

### A struct with types from the application

An amount of money has a currency and a quantity, and applications store them in different types. In
plain Rust, `Amount` takes two type parameters, which every function around it repeats. A
`#[cgp_module]` imports the types once, for the struct and its functions:

```rust
#[cgp_module]
#[use_type(HasCurrencyType.Currency, HasQuantityType.Quantity)]
pub mod transfers {
    use super::{HasCurrencyType, HasQuantityType};

    pub struct Amount {
        pub currency: Currency,
        pub quantity: Quantity,
    }

    pub fn within_limit(&self, #[implicit] max_quantity: &Quantity, amount: &Amount) -> bool {
        amount.quantity <= *max_quantity
    }
}
```

The application names the two types in its wiring. [CGP modules](/docs/concepts/cgp-modules) shows
how, and how code outside of the module uses the struct.

### A provider for each enum variant

A `match` over an enum holds the code of every variant in one place. With `#[derive_dispatch]`, each
variant gets a provider of its own, and the table connects the enum with them:

```rust
#[cgp_component(AreaCalculator)]
#[derive_dispatch]
pub trait CanCalculateArea<Shape> {
    fn area(&self, #[dispatch] shape: &Shape) -> f64;
}

#[derive(CgpData)]
pub enum AnyShape {
    Circle(Circle),
    Rectangle(Rectangle),
}

delegate_components! {
    DrawingApp {
        open AreaCalculatorComponent;

        @AreaCalculatorComponent.Circle: CircleArea,
        @AreaCalculatorComponent.Rectangle: RectangleArea,
        @AreaCalculatorComponent.AnyShape: UseDispatch,
    }
}
```

Another application can use the same providers for another enum, or another provider for circles.
[Dispatching on enum variants](/docs/concepts/dispatching) explains how the compiler still finds a
missing variant.

### More to explore

- **[Abstract types](/docs/concepts/abstract-types):** a context chooses types as well as
  implementations. A type such as the error stops being a parameter that every layer has to declare.
- **[Extensible records](/docs/concepts/extensible-records) and
  [variants](/docs/concepts/extensible-variants):** a derive gives generic code access to the fields
  or variants of a type, so that the code can work on any struct or enum.
- **[Handlers](/docs/concepts/handlers):** each step of a computation has the same interface, so a
  context can chain steps in its wiring.
- **[Namespaces](/docs/concepts/namespaces):** several contexts share a table, and each lists only
  what it adds.
- **[Higher-order providers](/docs/concepts/higher-order-providers):** a provider takes another one
  as a parameter, such as one that scales the area that the other calculates.

## The problems it solves

If one of these problems sounds familiar, the page beside it explains what CGP does about it:

| Problem | Explained in |
| --- | --- |
| Rust rejects two implementations of a trait for the same type | [Bypassing coherence](/docs/concepts/coherence) |
| A trait for a type you do not own needs a newtype | [Bypassing coherence](/docs/concepts/coherence) |
| Tests need a different implementation from production | [Consumer and provider traits](/docs/concepts/consumer-and-provider-traits) |
| A configuration file should choose the implementation | [Choosing a provider at runtime](/docs/concepts/runtime-choice) |
| Feature flags already select between backends | [Modularity Hierarchy](/docs/concepts/modularity-hierarchy) |
| Changing the error type or runtime touches every layer | [Modular error handling](/docs/concepts/modular-error-handling) |
| A library that logs picks `tracing` or `log` for its users | [Modular logging](/docs/concepts/modular-logging) |
| A constructor gains a parameter with every new part | [Application builders](/docs/concepts/application-builders) |
| A trait has grown until no implementation needs all of it | [Modularity Hierarchy](/docs/concepts/modularity-hierarchy) |
| An implementation's dependencies leak into the public interface | [Impl-side dependencies](/docs/concepts/impl-side-dependencies) |
| Generic parameters and their bounds repeat through every layer | [Abstract types](/docs/concepts/abstract-types) |
| Every new enum variant extends the same `match` | [Dispatching on enum variants](/docs/concepts/dispatching) |
| Generic code needs to work over any struct or enum | [Extensible records](/docs/concepts/extensible-records) |
| A wiring error buries its cause in generated types | [Checking your wiring](/docs/concepts/check-traits) |

## Where to go next

- **Run code:** the [Quickstart](/docs/quickstart), then the [Hello World
  tutorial](/docs/tutorials/hello). [Swap a Storage Backend per
  Application](/docs/tutorials/storage-backend) builds a storage example like this page's, step by
  step.
- **Understand the mechanism:** the [Concepts](/docs/concepts), starting with
  [Bypassing coherence](/docs/concepts/coherence).
- **Compare with what you know:** the [Comparisons](/docs/comparisons).
- **Look up a construct:** the [Reference](/docs/reference).
- **Decide whether CGP fits your project:** [Modularity
  Hierarchy](/docs/concepts/modularity-hierarchy) and the front page's [costs](/#costs).

---

*This page was written by an AI agent from the CGP knowledge base. Its examples were verified by
compiling them. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
