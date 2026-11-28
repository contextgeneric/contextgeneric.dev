---
title: 'Look up a type in a type-level table'
sidebar_label: 'Type-level tables'
sidebar_position: 3
description: 'How a trait with an associated type works as a compile-time map, shown in plain Rust beside the value-level code it mirrors.'
---

# Type-level tables

[Context-Generic Programming](/docs/) (CGP) extends Rust with pluggable trait implementations, and a
context's wiring records which implementation it selects for each component. That record is a
table, but not one the running program holds. It is a set of trait implementations that the
compiler looks up while it checks types.

This page shows how a trait can hold such a table, in plain Rust and without any CGP. Its tables
are plain types rather than contexts, and each lookup returns a `&'static str`, so you can set each one
beside the ordinary value-level code it mirrors, written with a global `HashMap`. Each section then
ends by naming the CGP construct built on its operation, with a link to the page that shows it at
work.

## A table and its entries

A trait whose only item is an associated type already works as a map. Each implementation is one
entry: the implementing type is the table, the trait's type parameter is the key, and the associated
type is the value. This table has two entries, which map `FooKey` to `Bar` and `BarKey` to `Baz`:

```rust
use core::any::type_name;

pub trait HasEntry<Key> {
    type Value;
}

pub struct MyTable;

pub struct FooKey;
pub struct BarKey;

pub struct Bar;
pub struct Baz;

impl HasEntry<FooKey> for MyTable {
    type Value = Bar;
}

impl HasEntry<BarKey> for MyTable {
    type Value = Baz;
}

pub fn get_foo_value<Table: HasEntry<FooKey>>() -> &'static str {
    type_name::<Table::Value>()
}

pub fn my_table_foo_value() -> &'static str {
    get_foo_value::<MyTable>()
}

#[test]
fn the_foo_entry_is_bar() {
    assert_eq!(my_table_foo_value(), type_name::<Bar>());
}
```

Reading an entry takes two steps. The bound `Table: HasEntry<FooKey>` asks whether the table has an
entry for `FooKey`, and `Table::Value` names the value stored there. That short form stands for
`<Table as HasEntry<FooKey>>::Value`, and Rust accepts it because only one bound in scope supplies a
`Value`. The function then turns the type into a string with
[`type_name`](https://doc.rust-lang.org/std/any/fn.type_name.html), which returns the type's full path
rather than the bare name `Bar`. That is why the test compares the result with `type_name::<Bar>()`.

At the value level, the same table is an ordinary map from strings to strings. A type-level table
is global: the program has one set of its entries, and any function can read them. Its value-level
counterpart is therefore a `static`:

```rust
use std::collections::HashMap;
use std::sync::LazyLock;

static MY_TABLE: LazyLock<HashMap<&'static str, &'static str>> =
    LazyLock::new(|| HashMap::from([("FooKey", "Bar"), ("BarKey", "Baz")]));

fn get_foo_value(table: &HashMap<&'static str, &'static str>) -> &'static str {
    table["FooKey"]
}

fn my_table_foo_value() -> &'static str {
    get_foo_value(&MY_TABLE)
}

assert_eq!(my_table_foo_value(), "Bar");
```

[`LazyLock`](https://doc.rust-lang.org/std/sync/struct.LazyLock.html) builds the map the first time it
is read, because a `static` needs a constant initializer and inserting into a `HashMap` is not
constant.

The two versions pass their table the same way. The value-level `get_foo_value` receives it as an
argument, while the type-level one receives it as the type parameter `Table`, and in both,
`my_table_foo_value` passes the global table in.

The key can be a parameter too: `get_value<Table: HasEntry<Key>, Key>()` reads whichever entry its
caller names, as a value-level function would take the key as a second argument.

In CGP, this trait is [`DelegateComponent<Key>`](/docs/reference/traits/wiring/delegate_component),
with a context as the table and a component as the key. Its associated type is named `Delegate`, and
[`delegate_components!`](/docs/reference/macros/delegate_components) writes one implementation per
entry. A context read this way is a type-level dictionary of its providers, which the blog post
[Trying Incoherent Rust today](/blog/incoherent-rust-today#context-as-dictionary) compares with the
dictionaries of dictionary-passing style.

## Duplicate and missing keys

[Coherence](/docs/reference/glossary#coherence), Rust's rule that a trait has at most one
implementation for a given type and set of parameters, makes this trait a map rather than a list of
pairs. A second entry for the same key would be a second implementation of
`HasEntry<FooKey>` for `MyTable`, and the compiler rejects it:

```rust
impl HasEntry<FooKey> for MyTable {
    type Value = Bar;
}

// error[E0119]: conflicting implementations of trait `HasEntry<FooKey>` for type `MyTable`
impl HasEntry<FooKey> for MyTable {
    type Value = Baz;
}
```

A missing key fails at compile time as well. Asking for `FooKey` in a table without that entry does
not compile:

```rust
pub struct OtherTable;

// error[E0277]: the trait bound `OtherTable: HasEntry<FooKey>` is not satisfied
get_foo_value::<OtherTable>();
```

The `HashMap` version finds the same mistake only when the program runs: indexing a map that lacks
the key panics, and `get` returns `None`.

Keys can be generic, and a generic key covers every type it matches. An entry for every `Vec<T>`
therefore overlaps an entry for `Vec<u8>`, and the compiler rejects the pair rather than choosing the
more specific one:

```rust
impl<T> HasEntry<Vec<T>> for MyTable {
    type Value = Bar;
}

// error[E0119]: conflicting implementations of trait `HasEntry<Vec<u8>>` for type `MyTable`
impl HasEntry<Vec<u8>> for MyTable {
    type Value = Baz;
}
```

The compiler resolves every lookup while it checks types, so the compiled program contains no table
and never consults one.

CGP's wiring tables follow the same rules. The
[common mistakes on `DelegateComponent`](/docs/reference/traits/wiring/delegate_component#common-mistakes)
show the errors that a missing entry and a duplicate entry produce there.

## A lookup as a type

A type can also answer a question by reading a table it is given. The trait `HasStaticStringFor<Key>`
works as a function from a key to a string, and `Lookup<Table>` implements it by reading `Table`:

```rust
use core::marker::PhantomData;

pub trait HasStaticStringFor<Key> {
    fn static_string() -> &'static str;
}

pub struct Lookup<Table>(pub PhantomData<Table>);

impl<Table, Key> HasStaticStringFor<Key> for Lookup<Table>
where
    Table: HasEntry<Key>,
{
    fn static_string() -> &'static str {
        type_name::<Table::Value>()
    }
}

#[test]
fn lookup_reads_the_table() {
    assert_eq!(
        <Lookup<MyTable> as HasStaticStringFor<FooKey>>::static_string(),
        type_name::<Bar>(),
    );
}
```

The `where` clause is a precondition that the compiler checks at each use: `Lookup<MyTable>` answers
`FooKey` because `MyTable` has an entry for it, and it would not compile for a key the table lacks.
[`PhantomData`](https://doc.rust-lang.org/std/marker/struct.PhantomData.html) lets the struct name
`Table` without storing a value of it, since the table exists only as a type.

At the value level, the table and the key are both arguments:

```rust
fn lookup(table: &HashMap<&'static str, &'static str>, key: &str) -> &'static str {
    table[key]
}

assert_eq!(lookup(&MY_TABLE, "BarKey"), "Baz");
```

In CGP, the legacy [`UseDelegate`](/docs/reference/providers/use_delegate) is such a type: a provider
that reads the table it is given, keyed by the component's type parameter that `#[derive_delegate]`
names. New code uses the `open` statement instead, which the *Composite keys* section returns
to.

## Nested tables

An entry's value can itself answer a question, which gives a lookup in two steps.
`Forward<Table, KeyB>` reads `Table`'s entry for `KeyB`, then asks the type it finds there about `KeyA`:

```rust
pub struct Forward<Table, KeyB>(pub PhantomData<(Table, KeyB)>);

impl<Table, KeyA, KeyB> HasStaticStringFor<KeyA> for Forward<Table, KeyB>
where
    Table: HasEntry<KeyB>,
    Table::Value: HasStaticStringFor<KeyA>,
{
    fn static_string() -> &'static str {
        <Table::Value as HasStaticStringFor<KeyA>>::static_string()
    }
}

pub struct OuterTable;
pub struct InnerKey;

impl HasEntry<InnerKey> for OuterTable {
    type Value = Lookup<MyTable>;
}

#[test]
fn forward_reads_both_tables() {
    assert_eq!(
        <Forward<OuterTable, InnerKey> as HasStaticStringFor<FooKey>>::static_string(),
        type_name::<Bar>(),
    );
}
```

The outer table's entry for `InnerKey` is `Lookup<MyTable>`, so `Forward<OuterTable, InnerKey>`
answers `FooKey` by reading `MyTable`. Each step is its own bound in the `where` clause, and the
compiler proves both.

At the value level, the same shape is a global map whose values refer to other global maps, just as
the entry `Lookup<MyTable>` names `MyTable` rather than copying it:

```rust
static OUTER_TABLE: LazyLock<HashMap<&'static str, &'static HashMap<&'static str, &'static str>>> =
    LazyLock::new(|| HashMap::from([("InnerKey", &*MY_TABLE)]));

fn forward(
    outer: &HashMap<&'static str, &'static HashMap<&'static str, &'static str>>,
    key_b: &str,
    key_a: &str,
) -> &'static str {
    outer[key_b][key_a]
}

assert_eq!(forward(&OUTER_TABLE, "InnerKey", "FooKey"), "Bar");
```

In CGP, an entry whose value is a [`UseDelegate`](/docs/reference/providers/use_delegate) has this
nested shape: the context's entry for a component names a `UseDelegate` table, which is then asked
about the component's type parameter, just as `OuterTable`'s `Lookup` entry is asked about `FooKey`.

## Prototype chains

The tables so far answer questions through a separate reader type, such as `Lookup` or `Forward`. A
table can also answer a question itself, by asking the value in one of its own entries. Prototype-based
languages such as JavaScript look up a method the same way: an object that lacks the method asks its
prototype, which may ask its own prototype in turn.

```rust
impl<Table> HasStaticStringFor<FooKey> for Table
where
    Table: HasEntry<FooKey>,
    Table::Value: HasStaticStringFor<FooKey>,
{
    fn static_string() -> &'static str {
        <Table::Value as HasStaticStringFor<FooKey>>::static_string()
    }
}

impl HasStaticStringFor<FooKey> for Bar {
    fn static_string() -> &'static str {
        type_name::<Self>()
    }
}

pub struct Parent;
pub struct Child;

impl HasEntry<FooKey> for Parent {
    type Value = Bar;
}

impl HasEntry<FooKey> for Child {
    type Value = Parent;
}

#[test]
fn the_chain_reaches_bar() {
    assert_eq!(<Child as HasStaticStringFor<FooKey>>::static_string(), type_name::<Bar>());
}
```

`Bar` answers `FooKey` with an implementation of its own. `Parent` has none, so the blanket
implementation answers for it by asking `Bar`, the value of its entry for `FooKey`. `Child` asks `Parent`
in the same way, and the lookup walks the chain from `Child` to `Bar`. `MyTable` answers too, since its
entry for `FooKey` is `Bar`.

The blanket implementation covers one fixed key, `FooKey`, which the crate that defines the tables owns.
Because the key is fixed, the implementation can coexist with leaves such as `Bar` and with the reader
`Lookup`. Over every key at once, it would overlap `Lookup`, because another crate could give the reader
an entry under a key of its own:

```rust
impl<Table, Key> HasStaticStringFor<Key> for Table
where
    Table: HasEntry<Key>,
    Table::Value: HasStaticStringFor<Key>,
{
    fn static_string() -> &'static str {
        <Table::Value as HasStaticStringFor<Key>>::static_string()
    }
}

// error[E0119]: conflicting implementations of trait `HasStaticStringFor<_>` for type `Lookup<_>`
//   note: downstream crates may implement trait `HasEntry<_>` for type `Lookup<_>`
```

That overlap is also why `Lookup`, `Forward`, and `Redirect` are reader types rather than tables.

A JavaScript object can also define a property of its own that hides the one its prototype supplies.
A table cannot do that. An implementation of its own beside an entry for the same key is a second
implementation that could apply, and coherence rejects it:

```rust
pub struct Shadow;

impl HasEntry<FooKey> for Shadow {
    type Value = Bar;
}

// error[E0119]: conflicting implementations of trait `HasStaticStringFor<FooKey>` for type `Shadow`
impl HasStaticStringFor<FooKey> for Shadow {
    fn static_string() -> &'static str {
        "Shadow"
    }
}
```

Each table therefore either answers the question itself or delegates it through its entry.

At the value level, the same chain is a set of global objects, each with entries of its own and an
optional link to the next object:

```rust
pub struct Object {
    pub own: HashMap<&'static str, &'static str>,
    pub proto: Option<&'static Object>,
}

fn get(object: &Object, key: &str) -> Option<&'static str> {
    match object.own.get(key) {
        Some(value) => Some(*value),
        None => object.proto.and_then(|proto| get(proto, key)),
    }
}

static BAR: LazyLock<Object> = LazyLock::new(|| Object {
    own: HashMap::from([("FooKey", "Bar")]),
    proto: None,
});

static PARENT: LazyLock<Object> =
    LazyLock::new(|| Object { own: HashMap::new(), proto: Some(&*BAR) });

static CHILD: LazyLock<Object> =
    LazyLock::new(|| Object { own: HashMap::new(), proto: Some(&*PARENT) });

assert_eq!(get(&CHILD, "FooKey"), Some("Bar"));
```

The value-level `get` checks an object's own entries first, so it would let an object override what it
inherits. The type-level chain refuses that override.

In CGP, every component's provider trait has this blanket implementation, with the component's
marker type as the key, so a context answers through its wiring entry as `Child` answers through its
own. An [aggregate provider](./aggregate-providers.md) is a table in the middle of such a chain, and the
call trace on [Consumer and provider traits](./consumer-and-provider-traits.md#how-a-call-finds-its-provider)
follows one.

## Composite keys

A key can also be made of several types. A tuple of two keys is one key, so a single entry can
answer a pair:

```rust
impl HasEntry<(FooKey, BarKey)> for MyTable {
    type Value = Baz;
}

pub struct Redirect<Table, Prefix>(pub PhantomData<(Table, Prefix)>);

impl<Table, Prefix, Key> HasStaticStringFor<Key> for Redirect<Table, Prefix>
where
    Table: HasEntry<(Prefix, Key)>,
{
    fn static_string() -> &'static str {
        type_name::<<Table as HasEntry<(Prefix, Key)>>::Value>()
    }
}

#[test]
fn redirect_reads_the_pair() {
    assert_eq!(
        <Redirect<MyTable, FooKey> as HasStaticStringFor<BarKey>>::static_string(),
        type_name::<Baz>(),
    );
}
```

`Redirect<MyTable, FooKey>` fixes the first half of the key and takes the second half as its
question, so asking it about `BarKey` reads the entry for `(FooKey, BarKey)`. The listing writes the
projection in full to show which key the bound names, although `Table::Value` would also compile here,
since one bound supplies it.

At the value level, the key is a tuple of strings. A `HashMap` has a single key type, so the pairs
live in a second global map, while the type-level `MyTable` holds both kinds of key:

```rust
static MY_PAIR_TABLE: LazyLock<HashMap<(&'static str, &'static str), &'static str>> =
    LazyLock::new(|| HashMap::from([(("FooKey", "BarKey"), "Baz")]));

fn redirect(
    table: &HashMap<(&'static str, &'static str), &'static str>,
    prefix: &'static str,
    key: &'static str,
) -> &'static str {
    table[&(prefix, key)]
}

assert_eq!(redirect(&MY_PAIR_TABLE, "FooKey", "BarKey"), "Baz");
```

A generic position in a composite key matches every type there, as a generic key did. An entry for
every pair that starts with `FooKey` therefore overlaps the entry for `(FooKey, BarKey)`:

```rust
// error[E0119]: conflicting implementations of trait `HasEntry<(FooKey, BarKey)>` for type `MyTable`
impl<Key> HasEntry<(FooKey, Key)> for MyTable {
    type Value = Bar;
}
```

In CGP, [`RedirectLookup`](/docs/reference/providers/redirect_lookup) works as a `Redirect` whose keys
are type-level paths, and the `open` statement routes a component to it.
[Namespaces](./namespaces.md#presets-and-per-type-dispatch) shows the path entries it reads, which end
in a generic tail, so a shorter path covers every longer one beneath it.

## Entry ownership

Rust's [orphan rules](https://doc.rust-lang.org/reference/items/implementations.html#orphan-rules)
decide which crate may write an entry, because an entry is an implementation. A crate that owns a key
type can add an entry for it to a table it does not own:

```rust
// In a crate that depends on the crate defining `HasEntry` and `TheirTable`.
pub struct MyKey;
pub struct MyValue;

impl HasEntry<MyKey> for TheirTable {
    type Value = MyValue;
}
```

That crate cannot, however, add one entry for every table at once. In a crate other than the one
that defines `HasEntry`, `impl<Table> HasEntry<MyKey> for Table` fails with `E0210`: "type parameter
`Table` must be covered by another type when it appears before the first local type (`MyKey`)".

Turning the trait around removes that limit. When the key implements the trait and the table is its
parameter, the key's crate can write one entry that every table reads, even though the trait comes
from the other crate:

```rust
// In the crate that defines `HasEntry`:
pub trait InTable<Table> {
    type Value;
}

// In the crate that owns `MyKey`:
impl<Table> InTable<Table> for MyKey {
    type Value = MyValue;
}
```

`MyKey` is local and comes first in this implementation, so the orphan rules accept it for every
`Table`. In other words, the table is now written from the key's side.

In CGP, a [namespace](./namespaces.md#registering-from-the-components-side) entry has the shape of
`InTable`, which lets a component's crate register its route in a namespace that it does not own.

## What it costs

A table cannot express a preference. Every overlap is an error, whether between two entries or
between a generic entry and a specific one, so a table cannot hold a default beside the cases that
override it. For the same reason, a table in a [prototype chain](/docs/reference/glossary#prototype-chain) cannot override what it inherits.

Each lookup is a trait obligation, which the compiler proves rather than evaluates. A lookup that
needs its own answer overflows the trait solver, as when a table's entry is a `Forward` back to the
same table and key:

```rust
pub struct Loop;

impl HasEntry<FooKey> for Loop {
    type Value = Forward<Loop, FooKey>;
}

// error[E0275]: overflow evaluating the requirement `Forward<Loop, FooKey>: HasStaticStringFor<FooKey>`
<Forward<Loop, FooKey> as HasStaticStringFor<FooKey>>::static_string();
```

CGP meets the same limit with recursive types.
[Rust's own proposals](/docs/comparisons/rust-language-proposals#the-context-as-a-dictionary)
describes the workaround.

The table is also fixed when the program compiles. Unlike its `HashMap` counterpart, it cannot be
listed, iterated, or changed while the program runs, and each lookup adds work for the compiler.

## Where to go next

These pages show the same tables in CGP's wiring:

- [Consumer and provider traits](./consumer-and-provider-traits.md): How a call reaches its provider
  through a context's table.
- [Aggregate providers](./aggregate-providers.md): A table used as a provider and shared between
  contexts.
- [Namespaces](./namespaces.md): Tables written from the key's side, and path keys.
- [`DelegateComponent`](/docs/reference/traits/wiring/delegate_component) and
  [`delegate_components!`](/docs/reference/macros/delegate_components): The table trait and the macro
  that writes it.
- [`RedirectLookup`](/docs/reference/providers/redirect_lookup),
  [`UseDelegate`](/docs/reference/providers/use_delegate), [`Path!`](/docs/reference/macros/path), and
  [`PathCons`](/docs/reference/types/path_cons): Path keys and nested tables.
- [Blog post: Trying Incoherent Rust today](/blog/incoherent-rust-today#context-as-dictionary): The
  context as a type-level dictionary, compared with dictionary-passing style.
- [Comparison: Rust's own proposals](/docs/comparisons/rust-language-proposals): The context as a
  dictionary of providers, and the cycles it cannot yet express.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*