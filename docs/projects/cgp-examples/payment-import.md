---
title: 'Name the batch in every error and log line'
sidebar_label: 'payment-import'
sidebar_position: 2
description: 'A Rust example that imports payments: its functions raise errors and log without passing the batch along, and a test reads the log of its own application.'
---

# Name the batch in every error and log line

A service imports a file of payments each night. It stops at the first bad line, and its errors and
its log have to say which batch they belong to. This program is `payment-import`, one of the
[cgp-examples](./index.md) crates, built with [Context-Generic Programming](/docs/) (CGP). The
functions of the import never mention the batch in a message. The application adds it.

:::tip

### New to CGP?

The tutorial [Handle Errors and Log](/docs/tutorials/errors-and-logging) introduces the calls that
this program uses for errors and logs. [CGP modules](/docs/concepts/cgp-modules) explains how its
functions share a struct. This page can be read without either.

:::

## The problem

The file has one amount on each line, such as `3 EUR`. A bad line gives an error like this one, for
the batch `b7`:

```text
line 2: 11 is above the limit of 10 (batch b7)
```

Three different places know a part of this message. The function that compares the amount with the
limit knows neither the line nor the batch. The loop over the file knows the line. The batch is
known to the application alone. The log has to name the batch too, and a test should be able to read
it.

### Without CGP

The crate has the import as ordinary Rust too, in
[`plain.rs`](https://github.com/contextgeneric/cgp-examples/blob/main/payment-import/src/plain.rs).
Its functions take the batch as an argument, and use it only for their messages:

```rust
fn read_amount(batch: &str, max_quantity: u64, line: &str) -> Result<Amount, Error> {
    let amount = parse_amount(batch, line)?;

    if amount.quantity > max_quantity {
        bail!(
            "{} is above the limit of {max_quantity} (batch {batch})",
            amount.quantity
        );
    }

    Ok(amount)
}
```

This is clear, and fine for three functions. In a larger import, every function on the way carries
the batch, and each message has to name it. The plain version also prints its log with `println!`,
which a test cannot read, and it fixes `u64` and `String` for every user of the code.

## Run it

From the root of the [cgp-examples repository](https://github.com/contextgeneric/cgp-examples):

```sh
cargo test -p cgp-example-payment-import
```

The crate has six tests, and all of them pass:

```text
test each_error_names_the_batch_and_the_line ... ok
test the_plain_import_gives_the_same_errors ... ok
test the_nightly_import_logs_accepted_lines_alone ... ok
test an_amount_survives_its_text_form ... ok
test an_import_reports_and_logs_each_accepted_line ... ok
test an_import_stops_at_the_first_bad_line ... ok
```

The third one imports the lines `3 EUR` and `10 USD`, and compares what `tracing` prints with these
two lines:

```text
 INFO cgp_example_payment_import::import::payments: accepted batch="b7" line=1 quantity=3 currency=EUR
 INFO cgp_example_payment_import::import::payments: accepted batch="b7" line=2 quantity=10 currency=USD
```

## The import as a module

The functions and their structs are in one Rust module with the attribute
[`#[cgp_module]`](/docs/reference/macros/cgp_module):

```rust
#[cgp_module]
#[use_type(HasCurrencyType.Currency, HasQuantityType.Quantity)]
#[handle_error]
#[handle_log]
pub mod payments {
    use cgp::core::field::impls::CloneField;

    use crate::components::{HasCurrencyType, HasQuantityType};

    #[derive(Debug, PartialEq)]
    pub struct Amount {
        pub currency: Currency,
        pub quantity: Quantity,
    }

    // `Report`, `parse_amount`, `read_amount`, and `import` follow.
}
```

`Currency` and `Quantity` are not fixed here. Each application chooses them, as [the nightly
one](#the-nightly-application) does. The attribute turns the module into one trait, `Payments`,
whose methods are the public functions. The other attributes hold for every function inside, so each
can raise an error and log.

## Errors without the batch

`read_amount` is the function from above, without the argument `batch`:

```rust
fn read_amount(
    &self,
    #[implicit] max_quantity: &Quantity,
    line: &str,
) -> Result<Amount, Error> {
    let amount = self.parse_amount(line)?;

    if amount.quantity > *max_quantity {
        return Err(raise_error!(
            "{} is above the limit of {max_quantity}",
            amount.quantity
        ));
    }

    Ok(amount)
}
```

[`#[implicit]`](/docs/reference/attributes/implicit) reads the limit from a field of the
application, and `raise_error!` makes an error from the message. The loop in `import` adds the
number of the line, and writes the log:

```rust
for (index, line) in text.lines().enumerate() {
    let number = index + 1;
    log_debug!(line = number; "reading `{line}`");

    let amount = self.read_amount(line).wrap_error("line {number}")?;

    log_info!(
        line = number,
        quantity = %amount.quantity,
        currency = %amount.currency;
        "accepted"
    );
    accepted += 1;
}
```

No call names the batch, `anyhow`, or `tracing`.

## Where the batch comes from

Two small **providers**, named implementations that an application can choose, add the batch. The
first one receives each message that `raise_error!` makes, together with the application. It puts
the batch behind the message, and passes the result on to another provider, `Inner`:

```rust
#[cgp_impl(new WithBatch<Inner>)]
#[use_type(HasErrorType.Error)]
impl<'a, Inner> ErrorRaiserWithContext<FormattedArguments<'a>>
where
    Inner: for<'b> ErrorRaiser<Self, FormattedArguments<'b>>,
{
    fn raise_error_with_context(
        &self,
        #[implicit] batch: &str,
        message: FormattedArguments<'a>,
    ) -> Error {
        Inner::raise_error(FormattedArguments::new(format_args!(
            "{} (batch {batch})",
            message.arguments
        )))
    }
}
```

The second one gives the field `batch` to each log line:

```rust
#[cgp_impl(new BatchField)]
impl CommonLogFieldsGetter {
    const COMMON_LOG_KEYS: &'static [&'static str] = &["batch"];

    fn with_common_log_values<R>(
        &self,
        #[implicit] batch: &str,
        cont: impl FnOnce(&[&dyn LogValue]) -> R,
    ) -> R {
        cont(&[&batch])
    }
}
```

The pages of [`CanRaiseErrorWithContext`](/docs/reference/components/can_raise_error_with_context)
and [`HasCommonLogFields`](/docs/reference/components/has_common_log_fields) describe the two traits
behind them.

## The nightly application

`NightlyImport` is the **context**, a type that stands for the application and holds its choices.
Its fields are the values that the functions and the two providers read:

```rust
#[derive(HasField)]
pub struct NightlyImport {
    pub batch: String,
    pub max_quantity: u64,
}

delegate_components! {
    NightlyImport {
        namespace DefaultNamespace;

        CurrencyTypeProviderComponent: UseType<Currency>,
        QuantityTypeProviderComponent: UseType<u64>,

        @cgp.core.error.ErrorTypeProviderComponent: UseAnyhowErrorType,
        @cgp.core.error.raiser.ErrorRaiserWithContextComponent: WithBatch<RaiseAnyhowError>,
        @cgp.core.error.wrapper: RaiseAnyhowError,

        @cgp.core.log.logger: LogToTracing,
        @cgp.core.log.fields: BatchField,
        // No subscriber can turn these calls on, and an optimized build leaves their code out.
        @cgp.core.log.filter.LogFilterComponent.LevelDebug: IgnoreLog,
        @cgp.core.log.filter.LogFilterComponent.LevelInfo: LogToTracing,
    }
}
```

The table is the **wiring** of the application, in three groups:

- **Types:** the currency is an enum with `EUR` and `USD`, and the quantity a `u64`.
- **Errors:** [`anyhow`](/docs/projects/cgp-crates/error-backends/cgp-error-anyhow) holds them, and
  `WithBatch` stands in front of it for the messages.
- **Logs:** [`tracing`](/docs/projects/cgp-crates/logging-backends/cgp-log-tracing) records the
  lines, `BatchField` adds the batch, and [`IgnoreLog`](/docs/reference/providers/log/ignore_log)
  drops the debug line of each amount.

## The application of the tests

The tests have a context of their own, `TestImport`, with the same import and other choices. Any
word is a currency there, and the log goes into a field:

```rust
@cgp.core.log.logger: RecordLog,
@cgp.core.log.fields: BatchField,
@cgp.core.log.filter: EnableLog,
```

`RecordLog` is a provider of the test, which writes each call as one line into a list.
[`EnableLog`](/docs/reference/providers/log/enable_log) lets every level through, so the test also
sees the debug line of the amount that failed:

```text
LevelDebug reading `11 EUR` batch=b7 line=2
```

Each test creates its own application, so no two tests share a log.

## Try a change

In `payment-import/src/contexts/nightly_import.rs`, replace `IgnoreLog` with `LogToTracing` in the
entry for `LevelDebug`. The test of the nightly log fails now, because its subscriber accepts every
level and gets four lines:

```text
DEBUG cgp_example_payment_import::import::payments: reading `3 EUR` batch="b7" line=1
 INFO cgp_example_payment_import::import::payments: accepted batch="b7" line=1 quantity=3 currency=EUR
DEBUG cgp_example_payment_import::import::payments: reading `10 USD` batch="b7" line=2
 INFO cgp_example_payment_import::import::payments: accepted batch="b7" line=2 quantity=10 currency=USD
```

Put `IgnoreLog` back, and name `NoCommonLogFields` from `cgp::core::log` in place of `BatchField`.
The two lines are left, without the batch:

```text
 INFO cgp_example_payment_import::import::payments: accepted line=1 quantity=3 currency=EUR
 INFO cgp_example_payment_import::import::payments: accepted line=2 quantity=10 currency=USD
```

Neither change touches the import.

## The pattern

The program shows **details from the context**. A function says what went wrong or what it did, and
the application adds what it alone knows. This is useful where many functions work on one request,
one job, or one customer, and each message should name it.

`WithBatch` adds the batch to messages only. An application whose functions also raise errors of
other types, such as `std::io::Error`, needs an entry for each of them. [Modular error
handling](/docs/concepts/modular-error-handling#details-that-the-context-knows) explains the
details.

The module is one trait with one implementation, and `check_components!` cannot check it. An entry
that an application lacks is reported where `import` is called first, which is in the tests here.

## Where to go next

- [`expression`](./expression/index.md): the next crate, an interpreter that gains operators without
  a change to old code.
- [Modular logging](/docs/concepts/modular-logging): the filter, the logger, and the fields of a
  context.
- [CGP modules](/docs/concepts/cgp-modules): how functions share a struct whose field types the
  application chooses.
- [cgp-crates](/docs/projects/cgp-crates): the crates for `anyhow`, `tracing`, and other libraries.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the project's source. See [How AI is used in this
project](/docs/ai/disclaimer#documentation-and-reference-pages).*
