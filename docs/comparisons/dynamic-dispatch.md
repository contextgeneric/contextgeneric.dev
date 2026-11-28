---
sidebar_label: 'Dynamic dispatch'
sidebar_position: 9
description: 'How vtables, prototype chains, and dictionary lookup choose a method at runtime, and how Context-Generic Programming makes the same choice at compile time with static dispatch, beside dyn Trait.'
---

# Dynamic dispatch, dynamic typing, and prototypal inheritance

How does a method call find the code it runs? [Context-Generic Programming](/docs/) (CGP) extends Rust with
pluggable trait implementations, chosen at compile time: each context names its implementations in a table, and the
compiler resolves a call through that table to a direct call, with static dispatch in place of a vtable lookup.
Dynamic dispatch answers the same question at runtime. This page is for readers who know vtables in C++,
Java, or Rust's `dyn Trait`, or prototypes and classes in JavaScript and Python. It explains each answer, then shows
where CGP's lookup matches and differs. CGP is a library on stable Rust, its consumer traits are ordinary traits, and
it works beside runtime dispatch rather than replacing it.

## In your terms

A **context** is the type a CGP method runs on, supplying data through its fields and implementations through its
wiring. It plays the receiver's role:

| In dynamic dispatch | In CGP |
| --- | --- |
| An object receiving a method call | A context value |
| An interface declaring methods | A consumer trait within a **component** |
| An implementation of that interface | A **provider** |
| A vtable or method dictionary | A **wiring table**, walked by the compiler, whose compiled result is a direct call |
| A prototype or superclass | A table's entry for a component, such as an [aggregate provider](/docs/reference/glossary#aggregate-provider) |
| Checking that a receiver supports an operation | Trait bounds and `check_components!` |

## The idea

Dynamic dispatch chooses the code a call runs from a value known only at runtime. Dynamic typing is a separate
question, about when the call's validity is checked: Rust's `dyn Trait` dispatches at runtime but is checked at
compile time, while Python both checks and dispatches at runtime.

Ordinary Rust generics dispatch statically: a call through a `T: HasStaticStringFor<FooKey>` bound is compiled once for each concrete
type and calls the implementation directly. CGP does not add static dispatch, which Rust already has; it adds a
choice that each context records in a table.

The examples share one case, the keyed lookup of [Type-level tables](/docs/concepts/type-level-tables): `MyTable`
answers `FooKey` with `"Bar"` and `BarKey` with `"Baz"`, and `OtherTable` answers `FooKey` with `"Qux"`.

### A tag and a match

The simplest dynamic dispatch is an enum matched against its cases, or a C `switch` on a tag. The cases are fixed in
one place, and the value chooses among them at runtime:

```rust
pub enum Table {
    MyTable,
    OtherTable,
}

impl Table {
    pub fn foo_value(&self) -> &'static str {
        match self {
            Table::MyTable => "Bar",
            Table::OtherTable => "Qux",
        }
    }
}

fn main() {
    for table in [Table::MyTable, Table::OtherTable] {
        println!("{}", table.foo_value()); // Bar, then Qux
    }
}
```

For a small closed set it is often the clearest choice, as [Policy-based design](./policy-based-design.md) discusses.

### Tables of function pointers

A slot table gives each method a fixed position, and each implementation supplies a table of function pointers. The
call site knows the slot when it is compiled and reads the pointer when it runs. C++ stores a pointer to its class's
vtable in each object of a class with a virtual function. Under the
[Itanium C++ ABI](https://itanium-cxx-abi.github.io/cxx-abi/abi.html), which GCC and Clang use on Linux, the vtable
also holds offset-to-top and type information; the standard fixes neither. Here each key has its own interface, and
`MyTable` implements one for each key it answers:

```cpp
struct FooKey {};
struct BarKey {};

template <class Key>
struct HasStaticStringFor {
    virtual ~HasStaticStringFor() = default;
    virtual const char* static_string(Key) const = 0;
};

struct MyTable : HasStaticStringFor<FooKey>, HasStaticStringFor<BarKey> {
    const char* static_string(FooKey) const override { return "Bar"; }
    const char* static_string(BarKey) const override { return "Baz"; }
};
struct OtherTable : HasStaticStringFor<FooKey> {
    const char* static_string(FooKey) const override { return "Qux"; }
};

int main() {
    MyTable my_table;
    OtherTable other_table;
    const HasStaticStringFor<FooKey>* tables[] = {&my_table, &other_table};
    for (auto table : tables) std::puts(table->static_string(FooKey{}));  // Bar, then Qux
}
```

Java dispatches every instance method that is neither private nor static on its receiver. The JVM selects the
method from the receiver's class, then its superclasses, then a maximally specific default method of an interface, as the
[JVM specification](https://docs.oracle.com/javase/specs/) sets out in §5.4.6; the table layout is left to the
implementation.

Rust's `&dyn Trait` is a pointer to the value and a pointer to a vtable that holds, in the
[Reference](https://doc.rust-lang.org/reference/types/trait-object.html)'s words, "for each method of SomeTrait and
its supertraits that T implements, a pointer to T's implementation". The keyed trait becomes a trait object once its
method takes `&self`:

```rust
pub trait HasStaticStringFor<Key> {
    fn static_string(&self) -> &'static str;
}

pub struct FooKey;
pub struct MyTable;
pub struct OtherTable;

impl HasStaticStringFor<FooKey> for MyTable {
    fn static_string(&self) -> &'static str { "Bar" }
}

impl HasStaticStringFor<FooKey> for OtherTable {
    fn static_string(&self) -> &'static str { "Qux" }
}

fn main() {
    let tables: Vec<Box<dyn HasStaticStringFor<FooKey>>> = vec![Box::new(MyTable), Box::new(OtherTable)];
    for table in &tables {
        println!("{}", table.static_string()); // Bar, then Qux
    }
}
```

A trait whose method takes no receiver cannot be a trait object: the compiler rejects the receiverless
`HasStaticStringFor<FooKey>` of *Type-level tables* with `E0038`. A trait object must also fix its associated types in
its own type: `dyn HasError` fails with `E0191` until it is written `dyn HasError<Error = String>`.

Go pairs an interface value's data with an itab of method pointers for that interface and concrete type, as
[Russ Cox explains](https://research.swtch.com/interfaces). Here one interface covers the `FooKey` lookup:

```go
type HasFooValue interface{ FooValue() string } // one interface for the FooKey question

type MyTable struct{}
type OtherTable struct{}

func (MyTable) FooValue() string    { return "Bar" }
func (OtherTable) FooValue() string { return "Qux" }

func main() {
	tables := []HasFooValue{MyTable{}, OtherTable{}} // each value carries an itab
	for _, table := range tables {
		fmt.Println(table.FooValue()) // Bar, then Qux
	}
}
```

In C++ and Java, an inherited method's slot holds the inherited function itself, filled when the classes are
compiled, so the call reads one slot. A slot table also chooses functions, not the types they mention, so the
implementations behind one `dyn HasError<Error = String>` share their error type.

### Names along a chain of dictionaries

A dynamically typed language looks a method up by name while the call runs, first in the object and then along a
chain. In JavaScript, a property access checks the object's own properties and then asks its prototype, passing the
original receiver down unchanged, as the
[ECMAScript specification](https://tc39.es/ecma262/multipage/ordinary-and-exotic-objects-behaviours.html) defines
`OrdinaryGet`. Here `otherTable`'s prototype is `myTable`, whose prototype holds the shared method:

```js
const tables = { staticString(key) { return this[key]; } };                  // shared behavior
const myTable = Object.assign(Object.create(tables), { FooKey: "Bar", BarKey: "Baz" });
const otherTable = Object.assign(Object.create(myTable), { FooKey: "Qux" });  // its prototype is myTable

console.log(myTable.staticString("FooKey"));    // Bar
console.log(otherTable.staticString("FooKey")); // Qux: its own entry shadows myTable's
console.log(otherTable.staticString("BarKey")); // Baz: found on myTable through the chain
console.log(myTable.staticString("OtherKey"));  // undefined: a missing key shows up at runtime
const detached = otherTable.staticString;
detached("FooKey");                             // TypeError: a detached method loses `this`
```

The chain is data, so `Object.setPrototypeOf` can rewire it at runtime, and `class` syntax builds the same chain.
The receiver comes from the call: "the value of `this` depends on how the function is called", as
[MDN](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/this) puts it.

Python looks attributes up by name in the instance's own dictionary and along its class's method resolution order,
where a data descriptor on the class comes first, and falls back to `__getattr__`, as its
[descriptor guide](https://docs.python.org/3/howto/descriptor.html) describes. Because a class is itself a value, the
same lookup can choose a type:

```python
class MyTable:
    FooKey = "Bar"
    BarKey = "Baz"
    Error = ValueError  # a class is a value, so the same lookup can choose a type

class OtherTable:
    FooKey = "Qux"

def static_string_for(table, key):
    return getattr(table, key)  # looked up by name when the call runs

print(static_string_for(MyTable, "FooKey"))     # Bar
print(static_string_for(OtherTable, "FooKey"))  # Qux
print(static_string_for(MyTable, "Error").__name__)  # ValueError
static_string_for(OtherTable, "BarKey")         # AttributeError, raised only when this line runs
```

Smalltalk sends a message by consulting the receiver's class method dictionary, and Self delegates to prototype
objects, the model [Lieberman described in 1986](https://web.media.mit.edu/~lieber/Lieberary/OOP/Delegation/Delegation.html),
with `self` bound to the original receiver. Runtimes such as Self's and V8 speed these lookups up by caching them:
inline caches record the receiver's shape at a call site ([Hölzle, Chambers, and Ungar](https://bibliography.selflanguage.org/pics.html)),
and V8's [hidden classes](https://v8.dev/docs/hidden-classes) give objects of one layout a shared shape.

### Dictionaries passed as arguments

Haskell's type classes take another route. A constraint such as `HasStaticStringFor FooKey t` becomes a dictionary of
methods passed to the generic function, the translation
[Wadler and Blott](https://homepages.inf.ed.ac.uk/wadler/topics/type-classes.html) gave in 1989:

```haskell
{-# LANGUAGE MultiParamTypeClasses #-}

data FooKey = FooKey
data MyTable = MyTable

class HasStaticStringFor key table where
  staticString :: key -> table -> String

instance HasStaticStringFor FooKey MyTable where
  staticString _ _ = "Bar"

-- The constraint is passed to `twice` as a dictionary argument ...
twice :: HasStaticStringFor FooKey t => t -> String
twice t = staticString FooKey t ++ staticString FooKey t

-- ... which this version writes out by hand.
newtype Dict t = Dict { staticStringD :: t -> String }

twiceD :: Dict t -> t -> String
twiceD d t = staticStringD d t ++ staticStringD d t

main :: IO ()
main = do
  putStrLn (twice MyTable)                       -- BarBar
  putStrLn (twiceD (Dict (const "Bar")) MyTable)  -- BarBar
```

[Type classes](./type-classes.md) and [Rust's own proposals](./rust-language-proposals.md) compare this account with
CGP in full.

### Choosing on several arguments

Multiple dispatch, as in CLOS and [Julia](https://docs.julialang.org/en/v1/manual/methods/), chooses a method from
the runtime types of every argument, so the keyed lookup is one function dispatched on both the table and the key:

```julia
struct MyTable end
struct OtherTable end
struct FooKey end
struct BarKey end

static_string(::MyTable, ::FooKey) = "Bar"
static_string(::MyTable, ::BarKey) = "Baz"
static_string(::OtherTable, ::FooKey) = "Qux"

for (table, key) in [(MyTable(), FooKey()), (MyTable(), BarKey()), (OtherTable(), FooKey())]
    println(static_string(table, key))  # Bar, Baz, Qux: chosen by both runtime types
end
```

## How CGP expresses it

Every family above is a lookup keyed by the receiver, and they differ in when the key is known, where the table
lives, whether it can change, and whether the lookup can choose a type:

| Family | Key known | Table lives | Can change | Chooses a type |
| --- | --- | --- | --- | --- |
| Tag and `match` | at runtime, among fixed cases | in one `match` | no | no |
| Function-pointer table | slot at compile time, table at runtime | one per type | no | no |
| Dictionary chain | name at runtime | on each object | yes | yes, as a class value checked at runtime |
| Multiple dispatch | at runtime, on every argument | one generic function | yes, by adding methods | no |
| CGP wiring | at compile time | on the context's type | no, fixed at build | yes, checked at every use |

### Calls on a generic receiver

A CGP provider is written against a context it does not name, so its body can read like duck-typed code:

```rust
#[cgp_impl(new GreetHello)]
#[uses(HasName)]
impl Greeter {
    fn greet(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}
```

`self.name()` trusts the context to have a name, as a duck-typed call would, but `#[uses(HasName)]` turns that trust
into a trait bound. The compiler checks it when the component is used or checked with
[`check_components!`](/docs/reference/macros/check_components); a wiring entry alone checks nothing.
[Implicit arguments](/docs/concepts/implicit-arguments) give the same shape for a field read.

### A table on the context

A context's wiring is the keyed lookup of [Type-level tables](/docs/concepts/type-level-tables) under CGP's names: each
entry is one implementation of the table trait, keyed by the component, and the compiler reads it.
`Rectangle` is a [value context](/docs/reference/glossary#value-context) here, the shape whose area is computed:

```rust
delegate_components! {
    Rectangle {
        AreaCalculatorComponent: RectangleArea,
    }
}

// expands to the table entry:
// impl DelegateComponent<AreaCalculatorComponent> for Rectangle {
//     type Delegate = RectangleArea;
// }
```

### A chain walked by the compiler

An entry's value can be another table, and the lookup then has the shape of a
[prototype chain](/docs/reference/glossary#prototype-chain): every component's provider trait has a blanket
implementation that asks the value of a type's entry. Here `Person`'s entry names a shared table, `Defaults`:

```rust
delegate_components! {
    new Defaults {
        GreeterComponent: GreetHello,
        ErrorTypeProviderComponent: UseType<String>,
    }
}

delegate_components! {
    Person {
        [GreeterComponent, ErrorTypeProviderComponent]: Defaults,
    }
}
```

`Person` is a value context too, the value being greeted. `person.greet()` resolves through `Defaults` to
`GreetHello`, which reads `Person`'s `name`, so `Person` stays the context at every step, as `self` does in
Lieberman's delegation. The compiled call is direct, as a vtable's inherited slot is.

### Choosing types too

The same entry chooses a type: `Defaults` wires `ErrorTypeProviderComponent` to `UseType<String>`, so `Person`'s
error type is `String`. A trait object cannot vary its associated types, and Python's class values are checked only
at runtime, while CGP's chosen type is checked at every use.

### Answer or delegate

A type either answers a component with its own provider or delegates it through its entry, never both: the two
would be implementations that could both apply, which Rust's [coherence](/docs/reference/glossary#coherence)
rejects with `E0119`, as *Type-level tables* shows. Where a JavaScript own property shadows an inherited one, CGP
refuses the override.

### Namespaces and inheritance

A [namespace](/docs/concepts/namespaces) is a shared table that many contexts join, and it follows the same rule: a
context cannot redefine a key the namespace binds, but it can fill a path the namespace leaves open:

```rust
cgp_namespace! {
    new AppDefaults: AppNamespace {
        @app.FarewellComponent: SayGoodbye,
    }
}

delegate_components! {
    AppA {
        namespace AppDefaults;                // inherit every wiring the namespace binds

        @app.GreeterComponent: GreetHello,    // fill a slot the namespace leaves open
    }
}

cgp_namespace! {
    new QuietDefaults: AppDefaults {
        @app.GreeterComponent: GreetQuietly,  // a child namespace fills the same slot
    }
}
```

`AppA` is an [environmental context](/docs/reference/glossary#environmental-context), a type that stands for one
application's choices. The lookup through the namespace follows type-level paths with
[`RedirectLookup`](/docs/reference/providers/redirect_lookup), and the closer object-oriented analogy is an
abstract base class with abstract slots, since a child cannot redefine a concrete inherited member.

### Runtime values inside a context

Static wiring and runtime dispatch work together. A dyn-compatible consumer trait can be a `dyn Trait` over
different CGP contexts, each using its own wiring inside the call, and a context can hold trait objects or enums for
choices made at runtime.

## What each approach costs

Dynamic dispatch buys runtime choice, and its costs come from choosing late. A missing method fails only when the
call runs, as a `TypeError` in JavaScript or an `AttributeError` in Python. JavaScript's `this` depends on
the call, so a detached method loses its receiver. Dictionary lookup needs caches and hidden classes to run fast, and
an indirect call through a vtable can limit optimization, though a compiler may devirtualize a call whose target it
knows. Developers who add types to dynamic code report the other side: respondents to the
[2024 Typed Python survey](https://engineering.fb.com/2024/12/09/developer-tools/typed-python-2024-survey-meta/),
over 1,000 people asked about type hints, said they "value the ability to catch potential bugs early and the ease of
refactoring code". Rust's trait objects keep compile-time checks, under the dyn-compatibility rules.

CGP moves the choice into compilation and pays for it in declarations, wiring, and compile-time work. Static wiring
cannot discover plugins, replace a provider on a live value, or handle an undeclared operation. A lookup that needs
its own answer overflows the trait solver, as the cycle on *Type-level tables* shows. CGP's raw diagnostics expose
generated traits and types; [`cargo cgp check`](/docs/tooling/cargo-cgp/check) leads with the root cause for the
classes it recognizes, and the tool does not yet reshape every class. The
[Modularity Hierarchy](/docs/concepts/modularity-hierarchy) compares these costs with ordinary traits, generics, and
trait objects.

## Where runtime dispatch is the better choice

Runtime dispatch fits implementations chosen while the program runs: a collection of values of different types,
services selected from configuration, plugins, and behavior changed on a live object. An enum fits a small closed set
of cases. Plugin loading also needs a way to load code and agree on an interface, which a vtable alone does not
provide. CGP's wiring fits choices known when the program is built, where reusable providers justify the tables, and
a CGP context can hold `dyn Trait` values for the rest.

## What to expect that differs

These follow from CGP resolving its lookup at compile time:

- **A direct call:** the running program needs neither a wiring table nor a lookup; the provider's own work still
  runs, and a static call is not guaranteed to inline.
- **Answer or delegate:** a type cannot override an entry it inherits, because two implementations that could both
  apply break coherence.
- **One key per component:** each component's marker type is the key its blanket implementation reads, which lets
  that implementation coexist with every provider.
- **The original context:** the chain passes the context through every step, so the provider receives the value the
  method was called on.
- **Compile-time failures:** once the component is used or checked, a missing method is a compile error.
- **Types chosen too:** the lookup that chooses a provider chooses associated types, checked at every use.

## Where to go next

These pages go further:

- [Type-level tables](/docs/concepts/type-level-tables): Tables and the prototype chain in plain Rust.
- [Consumer and provider traits](/docs/concepts/consumer-and-provider-traits): How a call reaches its provider.
- [Aggregate providers](/docs/concepts/aggregate-providers) and [Namespaces](/docs/concepts/namespaces): Shared
  tables in the chain.
- [Type classes](./type-classes.md): Dictionary passing compared with CGP.
- [Row polymorphism](./row-polymorphism.md): Structural interfaces and field requirements.
- [Reflection](./reflection.md): Inspecting data and types at compile time or runtime.

## Sources

The CGP and Rust snippets were compiled against `cgp` 0.8.0 and rustc 1.100.0 in the site's verification crate, with
a `check_components!` assertion per wired context. The other snippets ran as shown, completed with their imports and
type declarations where the page elides them, on Node 25.4.0, Python 3.14.10, GCC 15.3.1 in C++23 mode, Go 1.27.4,
GHC 9.12.4, and Julia 1.13.4; the Java behavior was checked on OpenJDK 25.0.5 and is described in prose.

- [*Dynamic dispatch* (Wikipedia)](https://en.wikipedia.org/wiki/Dynamic_dispatch): late binding and message sends.
- [Itanium C++ ABI](https://itanium-cxx-abi.github.io/cxx-abi/abi.html): the vtable layout.
- [The Java Virtual Machine Specification](https://docs.oracle.com/javase/specs/): method selection.
- [The Rust Reference, *Trait object types*](https://doc.rust-lang.org/reference/types/trait-object.html): trait
  objects and their vtables.
- [Russ Cox, *Go Data Structures: Interfaces*](https://research.swtch.com/interfaces) and the
  [Go specification](https://go.dev/ref/spec): itabs and embedding.
- [ECMAScript, *Ordinary and exotic objects*](https://tc39.es/ecma262/multipage/ordinary-and-exotic-objects-behaviours.html)
  and [MDN, `this`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/this): prototype
  lookup and the receiver.
- [Python, *Descriptor guide*](https://docs.python.org/3/howto/descriptor.html), [*The Python 2.3 MRO*](https://docs.python.org/3/howto/mro.html),
  and the [glossary](https://docs.python.org/3/glossary.html#term-duck-typing): attribute lookup and duck typing.
- [Lieberman, *Using Prototypical Objects to Implement Shared Behavior in Object-Oriented Systems* (OOPSLA 1986)](https://web.media.mit.edu/~lieber/Lieberary/OOP/Delegation/Delegation.html):
  delegation.
- [Hölzle, Chambers, and Ungar, ECOOP '91](https://bibliography.selflanguage.org/pics.html) and
  [V8, *Maps (Hidden Classes)*](https://v8.dev/docs/hidden-classes): inline caches.
- [Wadler and Blott (POPL 1989)](https://homepages.inf.ed.ac.uk/wadler/topics/type-classes.html): dictionary passing.
- [Julia manual, *Methods*](https://docs.julialang.org/en/v1/manual/methods/): multiple dispatch.
- [2024 Typed Python survey](https://engineering.fb.com/2024/12/09/developer-tools/typed-python-2024-survey-meta/):
  why developers add type hints.

---

*An AI agent wrote this page using the CGP knowledge base. Its CGP code was verified against the library's source,
and its other snippets against the toolchains named in Sources. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
