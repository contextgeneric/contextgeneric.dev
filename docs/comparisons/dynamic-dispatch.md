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

Ordinary Rust generics dispatch statically: a call through a `T: Describe` bound is compiled once for each concrete
type and calls the implementation directly. CGP does not add static dispatch, which Rust already has; it adds a
choice that each context records in a table.

The examples share one case from [Type-level tables](/docs/concepts/type-level-tables#prototype-chains):
`describe` answered by `Bar`, reached from `Child` through `Parent`.

### A tag and a match

The simplest dynamic dispatch is an enum matched against its cases, or a C `switch` on a tag. The cases are fixed in
one place, and the value chooses among them at runtime:

```rust
pub enum Object {
    Bar,
    Baz,
}

impl Object {
    pub fn describe(&self) -> &'static str {
        match self {
            Object::Bar => "Bar",
            Object::Baz => "Baz",
        }
    }
}
```

For a small closed set this is often the clearest choice, as [Policy-based design](./policy-based-design.md)
discusses.

### Tables of function pointers

A slot table gives each method a fixed position, and each implementation supplies a table of function pointers. The
call site knows the slot when it is compiled and reads the pointer when it runs. C++ stores a pointer to its class's
vtable in each object of a class with a virtual function. Under the
[Itanium C++ ABI](https://itanium-cxx-abi.github.io/cxx-abi/abi.html), which GCC and Clang use on Linux, the vtable
also holds offset-to-top and type information; the standard fixes neither. Here `Child` inherits `Bar`'s slot
through `Parent`, and `Shadow` overrides it:

```cpp
struct Bar {
    virtual ~Bar() = default;
    virtual const char* describe() const { return "Bar"; }
};
struct Parent : Bar {};
struct Child : Parent {};
struct Shadow : Parent {
    const char* describe() const override { return "Own"; }
};

int main() {
    Child child;
    Shadow shadow;
    const Bar* objects[] = {&child, &shadow};
    for (const Bar* object : objects) std::puts(object->describe());  // Bar, then Own
}
```

Java works the same way for every instance method that is neither private nor static. The JVM selects the method
from the receiver's class, then its superclasses, then a maximally specific default method of an interface, as the
[JVM specification](https://docs.oracle.com/javase/specs/) sets out in §5.4.6; the table layout is left to the
implementation.

Rust's `&dyn Trait` is a pointer to the value and a pointer to a vtable that holds, in the
[Reference](https://doc.rust-lang.org/reference/types/trait-object.html)'s words, "for each method of SomeTrait and
its supertraits that T implements, a pointer to T's implementation". Rust has no implementation inheritance, so a
type that should behave like `Bar` forwards to it by hand:

```rust
pub trait Describe {
    fn describe(&self) -> &'static str;
}

pub struct Bar;
pub struct Parent {
    pub proto: Bar,
}

impl Describe for Bar {
    fn describe(&self) -> &'static str { "Bar" }
}

impl Describe for Parent {
    fn describe(&self) -> &'static str { self.proto.describe() } // forwarded by hand
}

let objects: Vec<Box<dyn Describe>> = vec![Box::new(Bar), Box::new(Parent { proto: Bar })];
```

A trait object has rules of its own. A trait whose method takes no receiver cannot be one, and the compiler rejects
`dyn Describe` with `E0038` when `describe` takes no `self`. A trait object must also fix its associated types in its
own type: `dyn HasError` fails with `E0191` until it is written `dyn HasError<Error = String>`.

Go pairs an interface value's data with an itab of method pointers for that interface and concrete type, as
[Russ Cox explains](https://research.swtch.com/interfaces). It also lacks inheritance, but embedding a struct promotes
its methods outward, and a method on the outer type wins
([Go specification](https://go.dev/ref/spec#Struct_types)):

```go
type Describer interface{ Describe() string }

type Bar struct{}

func (Bar) Describe() string { return "Bar" }

type Parent struct{ Bar }   // embedding promotes Bar's Describe
type Child struct{ Parent } // and Parent promotes it again

var d Describer = Child{}   // an interface value: data and an itab
```

A slot table flattens inheritance when the program is compiled: `Child`'s vtable holds `Bar::describe` itself, so
the call reads one slot. A slot table also chooses functions, not the types they mention, so the implementations
behind one `dyn HasError<Error = String>` share their error type.

### Names along a chain of dictionaries

A dynamically typed language looks a method up by name while the call runs, first in the object and then along a
chain. In JavaScript, a property access checks the object's own properties and then asks its prototype, passing the
original receiver down unchanged, as the
[ECMAScript specification](https://tc39.es/ecma262/multipage/ordinary-and-exotic-objects-behaviours.html) defines
`OrdinaryGet`:

```js
const bar = { describe() { return "Bar"; } };
const parent = Object.create(bar);   // parent's prototype is bar
const child = Object.create(parent); // child's prototype is parent

console.log(child.describe());       // Bar, found on bar through parent
child.describe = () => "Own";        // an own property shadows the inherited one
console.log(child.describe());       // Own
child.missing();                     // TypeError, raised only when this line runs
```

The chain is data, so `Object.setPrototypeOf` can rewire it at runtime, and `class` syntax builds the same chain.
The receiver comes from the call: "the value of `this` depends on how the function is called", as
[MDN](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/this) puts it, so a detached
method loses it. The lookups on *Type-level tables* look like this at runtime:

```js
const myTable = { FooKey: "Bar", BarKey: "Baz" };
const outerTable = { InnerKey: myTable };

console.log(myTable.FooKey);             // Bar
console.log(outerTable.InnerKey.FooKey); // Bar, a lookup in two steps
console.log(myTable.OtherKey);           // undefined: the missing key shows up at runtime
```

Python searches the instance's class along its method resolution order, checking the instance's own dictionary and
falling back to `__getattr__`, as its [descriptor guide](https://docs.python.org/3/howto/descriptor.html) describes,
with multiple inheritance ordered by [C3 linearization](https://docs.python.org/3/howto/mro.html). Because a class is
itself a value, the same lookup can choose a type:

```python
class Bar:
    def describe(self):
        return "Bar"

class Parent(Bar): pass
class Child(Parent): pass

print(Child().describe())                   # Bar
print([k.__name__ for k in Child.__mro__])  # the search order

class App:
    Error = ValueError          # a class is a value, so lookup can choose one

class TestApp(App):
    Error = KeyError

print(TestApp.Error.__name__)               # KeyError
```

Smalltalk sends a message by consulting the receiver's class method dictionary, and Self delegates to prototype
objects, the model [Lieberman described in 1986](https://web.media.mit.edu/~lieber/Lieberary/OOP/Delegation/Delegation.html),
with `self` bound to the original receiver. Runtimes make these lookups fast by caching them: inline caches record
the receiver's shape at a call site ([Hölzle, Chambers, and Ungar](https://bibliography.selflanguage.org/pics.html)),
and V8's [hidden classes](https://v8.dev/docs/hidden-classes) give objects of one layout a shared shape.

### Dictionaries passed as arguments

Haskell's type classes take another route. A constraint such as `Describe a` becomes a dictionary of methods that is
passed to the generic function, the translation
[Wadler and Blott](https://homepages.inf.ed.ac.uk/wadler/topics/type-classes.html) gave in 1989:

```haskell
class Describe a where
  describe :: a -> String

-- The constraint `Describe a` is passed to `twice` as a dictionary argument ...
twice :: Describe a => a -> String
twice x = describe x ++ describe x

-- ... which this version writes out by hand.
newtype DescribeDict a = DescribeDict { describeD :: a -> String }

twiceD :: DescribeDict a -> a -> String
twiceD d x = describeD d x ++ describeD d x
```

[Type classes](./type-classes.md) and [Rust's own proposals](./rust-language-proposals.md) compare this account with
CGP in full.

### Choosing on several arguments

Multiple dispatch, as in CLOS and [Julia](https://docs.julialang.org/en/v1/manual/methods/), chooses a method from
the runtime types of every argument:

```julia
collide(::Shape, ::Shape) = "generic"
collide(::Rect, ::Circle) = "rect-circle"
collide(::Circle, ::Rect) = "circle-rect"

shapes = Shape[Rect(), Circle()]
collide(shapes[1], shapes[2])  # "rect-circle", chosen by both runtime types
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

### A prototype chain walked by the compiler

A context's wiring is a table, as [Type-level tables](/docs/concepts/type-level-tables) shows in plain Rust, and the
lookup through it has the shape of a [prototype chain](/docs/reference/glossary#prototype-chain). Every component's provider trait has a blanket implementation
that reads a type's entry for the component and asks the value found there, which may be another table. In this
wiring, `Person` delegates to a shared table, `Defaults`, which names the provider:

```rust
delegate_components! {
    new Defaults {
        GreeterComponent: GreetHello,
        ErrorTypeProviderComponent: UseType<String>,
    }
}

#[derive(HasField)]
pub struct Person {
    pub name: String,
}

delegate_components! {
    Person {
        [GreeterComponent, ErrorTypeProviderComponent]: Defaults,
    }
}
```

`person.greet()` resolves from `Person` through `Defaults` to `GreetHello`, and `GreetHello` reads `Person`'s
`name`. `Person` is a [value context](/docs/reference/glossary#value-context) here, the value being greeted, and it
stays the context at every step of the chain, as `self` does in Lieberman's delegation. A provider called directly
receives whatever context its caller passes, so the guarantee belongs to the chain rather than to the provider. The
compiler resolves the chain before the program runs, and the compiled call is direct, the flattened result a vtable
also reaches.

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

Dynamic dispatch buys runtime choice, and its costs follow from choosing late. A missing method fails only when the
call runs, as a `TypeError` in JavaScript or an `AttributeError` in Python. JavaScript's `this` depends on
the call, so a detached method loses its receiver. Dictionary lookup needs caches and hidden classes to run fast, and
an indirect call through a vtable can limit optimization, though a compiler may devirtualize a call whose target it
knows. Developers who add types to dynamic code report the other side: respondents to the
[2024 Typed Python survey](https://engineering.fb.com/2024/12/09/developer-tools/typed-python-2024-survey-meta/),
over 1,000 people asked about type hints, said they "value the ability to catch potential bugs early and the ease of
refactoring code". Rust's trait objects keep compile-time checking but carry the dyn-compatibility rules above.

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

These differences follow from CGP resolving its lookup at compile time:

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

These pages explain the static mechanisms and the neighbouring comparisons:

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
