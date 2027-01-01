---
title: 'Recover a Send bound from an async trait method'
sidebar_label: 'Recovering Send bounds'
sidebar_position: 5
slug: /concepts/send-bounds
description: 'How a companion trait exposes a sendable future when an async CGP method leaves Send open, and why the forwarding implementation needs a concrete context.'
---

# Recovering `Send` bounds

A server handles each request in a task of its own, with `tokio::spawn`. The task may move between
threads, so Tokio accepts only a future that is `Send`. If the task awaits an async method of a
trait, this method has to return such a future too. But nothing in the trait says so:

```rust
#[cgp_component(ApiHandler)]
#[async_trait]
pub trait CanHandleApi<Api> {
    type Response;

    async fn handle_api(&self, _api: PhantomData<Api>) -> Self::Response;
}
```

This is a component of [Context-Generic Programming (CGP)](/docs/), and the gap is the same for
every Rust trait with an `async fn`. This page shows how to close it on stable Rust.

## What an async method promises

Rust reads `async fn handle_api(..) -> Self::Response` as a method that returns
`impl Future<Output = Self::Response>`. The future is not boxed, and the signature does not say
whether it is `Send`. CGP's [`#[async_trait]`](/docs/reference/macros/async_trait) changes nothing
about this. It only allows the lint that warns about an `async fn` in a public trait.

One implementation may return a future that is `Send`. Generic code that has only the bound
`App: CanHandleApi<Api>` cannot rely on it.

Leaving `Send` out of the signature permits implementations whose futures cannot move between
threads. Other implementations may return sendable futures, but generic callers have to allow for
either case. An explicit `+ Send` in the opaque return type would make the stronger promise
available to them.

## Why spawning needs a stronger bound

The distinction becomes relevant when a task must move between threads. For example,
[`tokio::spawn`](https://docs.rs/tokio/latest/tokio/task/fn.spawn.html) requires both the spawned
future and its output to be `Send + 'static`. If that task awaits `handle_api`, the awaited future
must allow the surrounding task to satisfy those requirements.

Adding `App: Send` does not close this gap. That bound allows the application value to move between
threads, but says nothing about the futures its methods return. The caller needs a requirement on
`handle_api`'s return type itself.

Return Type Notation would let a caller state the missing requirement directly:

```rust
// Not available on stable Rust:
fn spawn_handler<App, Api>(app: App)
where
    App: CanHandleApi<Api, handle_api(..): Send> + Send + 'static,
{
}
```

The `handle_api(..): Send` clause constrains the method's return type. The function body is omitted
here to isolate that bound. Return Type Notation is an
[unstable Rust feature](https://doc.rust-lang.org/unstable-book/language-features/return-type-notation.html),
so stable code needs another way to expose the guarantee.

## A companion trait with a sendable future

A companion trait can state `+ Send` directly on its method's return type. This declaration also
requires a sendable response and a `Send + Sync` context, and assumes `core::future::Future` is imported:

```rust
pub trait CanHandleApiSend<Api>: CanHandleApi<Api> + Send + Sync
where
    Self::Response: Send,
{
    fn handle_api_send(&self, api: PhantomData<Api>)
        -> impl Future<Output = Self::Response> + Send;
}
```

The resulting `CanHandleApiSend` is an ordinary trait, so it needs no component key or provider
wiring. By extending the original trait, it reuses its response type while adding a method whose
return type explicitly promises `Send`. Generic callers can request this stronger interface:

```rust
where
    App: CanHandleApiSend<Api>,
    App::Response: Send,
```

With these bounds, the caller can obtain a future known to be `Send` by calling `handle_api_send`.
Calling the original `handle_api` still gives only the original guarantee. The response bound also
appears at this use site because Rust requires the caller to establish the associated-type bound
from the companion trait's `where` clause.

The companion method supplies the missing sendability promise, but the task still needs to meet
the executor's other requirements. For example, a future borrowing a local `app` can be `Send`
without being `'static`. The surrounding task's lifetime and output therefore need attention
independently of this bound.

## Why forwarding implementations need concrete types

It might seem possible to implement this companion trait for every `App: CanHandleApi<Api>` by
awaiting `self.handle_api(api)`. But that implementation would still have to prove that the awaited
future is `Send`, and the generic bound supplies no such guarantee. Wrapping the call in another
async block carries the same uncertainty into the wrapper.

A concrete context and API let Rust check the actual selected implementation. In this fragment,
`MockApp` is wired to a `QueryBalance` provider whose response is `u64` and whose future is sendable:

```rust
impl CanHandleApiSend<QueryBalance> for MockApp {
    async fn handle_api_send(&self, api: PhantomData<QueryBalance>) -> u64 {
        self.handle_api(api).await
    }
}
```

Rust can now follow the concrete wiring and verify the selected provider's future against the
companion method's promise. If the provider holds a non-sendable value across an await, this
implementation can still fail. The forwarding body exposes a verified `Send` property rather than
changing the future's ability to move between threads.

## Other designs

The companion trait keeps the futures unboxed, and costs an implementation for each pair of a
context and an API. Two other designs avoid this:

- **The promise in the trait itself.** If every implementation has to return a `Send` future, write
  the method as `fn handle_api(..) -> impl Future<Output = Self::Response> + Send`. An
  implementation that holds an `Rc` across an `await` is then refused.
- **The crate `async-trait`.** Its attribute, which has the same name, returns a boxed future that
  is `Send`. Each call then allocates.

In both designs, the future holds a reference to the [context](/docs/reference/glossary#context), so
every context has to be `Sync`, and each provider says so with `#[uses(Sync)]`.

A task that stays on one thread, such as one from `tokio::task::spawn_local`, needs none of this.

## Where to go next

- [`#[async_trait]`](/docs/reference/macros/async_trait) in the reference compares CGP's attribute
  with the crate.
- [`CanSendRun`](/docs/reference/components/send_runner) is a companion trait that CGP has already,
  for a task without input and output.
- [Handlers](../generic-data/handlers.md) has async components whose futures leave the same question
  open.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
