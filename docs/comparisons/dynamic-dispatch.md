---
sidebar_label: 'Dynamic dispatch'
sidebar_position: 9
description: 'How vtables, prototype chains, and dictionary lookup choose a method at runtime, and how Context-Generic Programming makes the same choice at compile time with static dispatch, beside dyn Trait.'
---

# Dynamic dispatch, dynamic typing, and prototypal inheritance

How does a method call find the code it runs? [Context-Generic Programming](/docs/) (CGP) extends Rust with
pluggable trait implementations, chosen at compile time: each context names its implementations in a table, and the
compiler resolves a call through that table to a direct call, with static dispatch in place of a vtable lookup.
Dynamic dispatch answers the same question at runtime. This page is for readers who know vtables in C++ and Java,
Go's interfaces, or Rust's `dyn Trait`, or prototypes and classes in JavaScript and Python. It explains each answer,
then shows where CGP's lookup matches and differs. CGP is a library on stable Rust, its consumer traits are ordinary
traits, and it works beside runtime dispatch rather than replacing it.

## In your terms

A **[context](/docs/reference/glossary#context)** is the type a CGP method runs on, supplying data through its fields
and implementations through its wiring. It plays the receiver's role. The page follows one greeting through the
languages it compares, and this table maps each runtime piece of it onto CGP and the Concepts page that explains it:

| At runtime | In CGP | Explained in |
| --- | --- | --- |
| `context.greet()` | The [consumer trait](/docs/reference/glossary#consumer-trait) `CanGreet` | [Consumer and provider traits](/docs/concepts/consumer-and-provider-traits) |
| `greet_hello(context)`, a function given the context | The [provider](/docs/reference/glossary#provider) `GreetHello` | [Consumer and provider traits](/docs/concepts/consumer-and-provider-traits) |
| `context["name"]`, a field read by a string | `#[implicit] name: &str`, a field read by a type-level name | [Implicit arguments](/docs/concepts/implicit-arguments) |
| `context.name` in `greet_hello`, trusted to exist | The same field, a requirement of `GreetHello` that the compiler checks | [Impl-side dependencies](/docs/concepts/impl-side-dependencies) |
| `greet = greet_hello`, a class choosing its function | A [wiring](/docs/reference/glossary#wiring) entry in `delegate_components!`, keyed by `GreeterComponent` | [Type-level tables](/docs/concepts/type-level-tables) |
| `personPrototype`, an object that others ask | An [aggregate provider](/docs/reference/glossary#aggregate-provider) such as `PersonPrototype` | [Aggregate providers](/docs/concepts/aggregate-providers) |
| `undefined`, `AttributeError`, `TypeError` | `check_components!`, failing when the program is built | [Checking your wiring](/docs/concepts/check-traits) |

## The idea

Dynamic dispatch chooses the code a call runs from a value known only at runtime. Dynamic typing is a separate
question, about when the call's validity is checked: Rust's `dyn Trait` dispatches at runtime but is checked at
compile time, while Python both checks and dispatches at runtime.

Ordinary Rust generics dispatch statically: a call through a `T: CanGreet` bound is compiled once for each concrete
type and calls the implementation directly. CGP does not add
[static dispatch](/docs/reference/glossary#static-dispatch), which Rust already has; it adds a choice that each
context records in a table.

The examples share one case. Two greeters serve several contexts: one reads a `name`, and the other reads a
`salutation` and a `last_name`. Each context uses the greeter its fields suit, whatever other fields it carries.
Giving a context the wrong greeter is the mistake, and each approach reports it at a different time.

### Names looked up at runtime

A dynamically typed language looks a method up by name while the call runs, first in the object and then along a
chain.

A JavaScript object can be read as a dictionary, as
[MDN](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Property_accessors) puts it: its
property names are the keys, and a method is one of its entries. `context.greet()` finds the function under the name
`greet` in the receiver and calls it with the receiver as `this`. The function reads the fields it names from whatever
object that is, so objects of different shapes share it. Giving an object the wrong greeter is not an error here; the
missing fields read as `undefined`, and an object without `greet` throws only when the call runs:

```js
function greetHello() { return `Hello, ${this.name}!`; }
function greetFormally() { return `Good day, ${this.salutation} ${this.lastName}.`; }

const person = { name: "Ada", greet: greetHello };
const personWithAge = { name: "Bob", age: 30, greet: greetHello };
const formalPerson = { salutation: "Dr.", lastName: "Lovelace", greet: greetFormally };
const formalPersonWithEmail = { salutation: "Mr.", lastName: "Babbage", email: "cb@example.com", greet: greetFormally };

console.log(person.greet());                 // Hello, Ada!
console.log(personWithAge.greet());          // Hello, Bob!
console.log(formalPerson.greet());           // Good day, Dr. Lovelace.
console.log(formalPersonWithEmail.greet());  // Good day, Mr. Babbage.

console.log(person["name"]);                 // Ada: a field is an entry under a string key
console.log(person["greet"] === greetHello); // true: so is a method

const wrong = { name: "Eve", greet: greetFormally };
console.log(wrong.greet());                  // Good day, undefined undefined.
({ name: "Eve" }).greet();                   // TypeError, raised only when this line runs
```

Python looks attributes up by name as well. A function stored on a class becomes a method when an instance looks it
up, with the instance as its first argument, as the
[data model](https://docs.python.org/3/reference/datamodel.html#instance-methods) describes. `greet_hello` names no
class: it works on any context that has a `name`, so unrelated classes can share it. That is duck typing, and `Wrong`
shows its cost:

```python
def greet_hello(context):
    return f"Hello, {context.name}!"  # trusts the context to have a name

def greet_formally(context):
    return f"Good day, {context.salutation} {context.last_name}."

class Person:
    greet = greet_hello
    def __init__(self, name):
        self.name = name

class FormalPerson:
    greet = greet_formally
    def __init__(self, salutation, last_name):
        self.salutation, self.last_name = salutation, last_name

class Wrong:
    greet = greet_formally            # has no salutation
    def __init__(self, name):
        self.name = name

print(Person("Ada").greet())                    # Hello, Ada!
print(FormalPerson("Dr.", "Lovelace").greet())  # Good day, Dr. Lovelace.
print(getattr(Person("Ada"), "name"))           # Ada: a field is looked up by a string
Wrong("Eve").greet()                            # AttributeError, raised only when this line runs
```

The full lookup searches the instance's own dictionary and its class's method resolution order, where a data
descriptor on the class comes first, and falls back to `__getattr__`, as Python's
[descriptor guide](https://docs.python.org/3/howto/descriptor.html) describes.

When a JavaScript object lacks a property, the lookup asks its prototype, an ordinary object that `Object.create` links
to it, and passes the original receiver down unchanged, as the
[ECMAScript specification](https://tc39.es/ecma262/multipage/ordinary-and-exotic-objects-behaviours.html) defines
`OrdinaryGet`:

```js
const personPrototype = {
  greet() { return `Hello, ${this.name}!`; },
};

const person = Object.create(personPrototype);  // person asks personPrototype for what it lacks
person.name = "Ada";

console.log(person.greet());  // Hello, Ada!: greet is found on personPrototype, with `this` as person
```

The chain is data, so `Object.setPrototypeOf` can rewire it while the program runs. The receiver comes from the call:
"the value of `this` depends on how the function is called", as
[MDN](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/this) puts it, so a method taken
off its object loses its receiver.

Smalltalk sends a message by consulting the receiver's class method dictionary, and Self delegates to prototype
objects, the model [Lieberman described in 1986](https://web.media.mit.edu/~lieber/Lieberary/OOP/Delegation/Delegation.html),
with `self` bound to the original receiver. Runtimes such as Self's and V8 speed these lookups up by caching them:
inline caches record the receiver's shape at a call site ([Hölzle, Chambers, and Ungar](https://bibliography.selflanguage.org/pics.html)),
and V8's [hidden classes](https://v8.dev/docs/hidden-classes) give objects of one layout a shared shape.

### Method tables

A slot table gives each method a fixed position, and each implementation supplies a table of function pointers. The
call site knows the slot when it is compiled and reads the pointer when it runs.

Java dispatches every instance method that is neither private nor static on its receiver. The JVM selects the
method from the receiver's class, then its superclasses, then a maximally specific default method of an interface, as
the [JVM specification](https://docs.oracle.com/javase/specs/) sets out in §5.4.6; the table layout is left to the
implementation.

Java checks at compile time that every `CanGreet` has a `greet`, and chooses the code at runtime from the receiver's
class. Each value below is held as a `CanGreet`, so its call goes through the interface, and each class
writes its own body, since each reads its own class's fields. The example is a compact source file, final since Java
25 under [JEP 512](https://openjdk.org/jeps/512), so it needs neither imports nor a wrapping class:

```java
interface CanGreet {
    String greet();
}

record Person(String name) implements CanGreet {
    public String greet() { return "Hello, " + name + "!"; }
}

record FormalPerson(String salutation, String lastName) implements CanGreet {
    public String greet() { return "Good day, " + salutation + " " + lastName + "."; }
}

void main() {
    CanGreet person = new Person("Ada");
    CanGreet formalPerson = new FormalPerson("Dr.", "Lovelace");

    IO.println(person.greet());        // Hello, Ada!
    IO.println(formalPerson.greet());  // Good day, Dr. Lovelace.
}
```

Rust's `&dyn Trait` is a pointer to the value and a pointer to a [vtable](/docs/reference/glossary#vtable) that holds,
in the [Reference](https://doc.rust-lang.org/reference/types/trait-object.html)'s words, "for each method of
SomeTrait and its supertraits that T implements, a pointer to T's implementation". A call on a concrete type would be
a direct call, so each value here is a `&dyn CanGreet`:

```rust
pub trait CanGreet {
    fn greet(&self) -> String;
}

pub struct Person { pub name: String }
pub struct FormalPerson { pub salutation: String, pub last_name: String }

impl CanGreet for Person {
    fn greet(&self) -> String { format!("Hello, {}!", self.name) }
}

impl CanGreet for FormalPerson {
    fn greet(&self) -> String { format!("Good day, {} {}.", self.salutation, self.last_name) }
}

fn main() {
    let person: &dyn CanGreet = &Person { name: "Ada".into() };
    let formal_person: &dyn CanGreet =
        &FormalPerson { salutation: "Dr.".into(), last_name: "Lovelace".into() };

    println!("{}", person.greet());        // Hello, Ada!
    println!("{}", formal_person.greet()); // Good day, Dr. Lovelace.
}
```

A Go interface value pairs the data with an itab, the method pointers for that interface and the value's concrete
type, as [Russ Cox explains](https://research.swtch.com/interfaces). A type satisfies an interface by having its
methods. Each variable here is a `CanGreet`:

```go
type CanGreet interface{ Greet() string }

type Person struct{ Name string }
type FormalPerson struct{ Salutation, LastName string }

func (p Person) Greet() string       { return "Hello, " + p.Name + "!" }
func (p FormalPerson) Greet() string { return "Good day, " + p.Salutation + " " + p.LastName + "." }

func main() {
	var person CanGreet = Person{"Ada"}
	var formalPerson CanGreet = FormalPerson{"Dr.", "Lovelace"}

	fmt.Println(person.Greet())       // Hello, Ada!
	fmt.Println(formalPerson.Greet()) // Good day, Dr. Lovelace.
}
```

C++ virtual methods dispatch on the receiver as Java's methods do. Each object of a class with a virtual function
stores a pointer to its class's vtable. Under the
[Itanium C++ ABI](https://itanium-cxx-abi.github.io/cxx-abi/abi.html), which GCC and Clang use on Linux, the vtable
also holds offset-to-top and type information; the standard fixes neither. A C++ template instead chooses at compile
time, which [Policy-based design](./policy-based-design.md) compares with CGP.

### Choosing on several arguments

Multiple dispatch, as in CLOS and [Julia](https://docs.julialang.org/en/v1/manual/methods/), chooses a method from the
runtime types of every argument rather than the receiver's alone.

### Reusing methods across fields

Java, Rust, and Go reuse a method across types only through what the types share. Each class and type above writes its
own `greet`, because a method reads only the fields its type declares, and an interface value or a
[trait object](/docs/reference/glossary#trait-object) exposes methods but no fields. Sharing a method between types
with different fields, when it is chosen at runtime, takes another language feature: a shared base type that holds
the fields, a dynamic cast to an interface the object did not declare, or [reflection](./reflection.md), which reads a
field by its name. A cast or a reflective read that meets the wrong type fails when it runs. Languages with structural
record types or rows, such as TypeScript and PureScript, check a function's field requirements without those
declarations, which [Row polymorphism](./row-polymorphism.md) compares with CGP.

## How CGP expresses it

Every family above is a lookup keyed by the receiver. The families differ in what chooses the code, when a missing
method shows up, and whether the choice can change:

| Family | Code chosen by | A missing method | Can change |
| --- | --- | --- | --- |
| Dictionary (JavaScript, Python) | A name looked up in the receiver | Found when the line runs | Yes |
| Method table (Java, C++, Rust `dyn`, Go) | The receiver's class or vtable | A compile error | No |
| Multiple dispatch (CLOS, Julia) | The runtime types of every argument | Found when the line runs | Yes, by adding methods |
| CGP wiring | The context's table, read by the compiler | A compile error once used or checked | No, fixed at build |

Every context below is a [value context](/docs/reference/glossary#value-context), the value being greeted.

### Calls on a generic receiver

`CanGreet` is the interface callers use, as in Java, Rust, and Go above. The component adds providers: each names an
implementation written against a context it does not name, like the Python functions. `GreetHello` reads `name` as
`greet_hello` does, but its `#[implicit]` argument turns that trust into a requirement the compiler checks. Each
provider reads its fields by names that are types rather than strings:

```rust
#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) -> String {
        format!("Hello, {name}!")
    }
}

#[cgp_impl(new GreetFormally)]
impl Greeter {
    fn greet(&self, #[implicit] salutation: &str, #[implicit] last_name: &str) -> String {
        format!("Good day, {salutation} {last_name}.")
    }
}
```

[Consumer and provider traits](/docs/concepts/consumer-and-provider-traits#splitting-one-trait-in-two) explains the
split into a consumer and a provider trait, [Implicit arguments](/docs/concepts/implicit-arguments) the field reads, and
[Impl-side dependencies](/docs/concepts/impl-side-dependencies) why the fields stay out of `CanGreet`.

### A table on the context

Each context names its provider in a table, as a Python class names its function with `greet = greet_hello`. The key
is the type `GreeterComponent`, and the compiler reads the table, so `person.greet()` compiles to a direct call. A
context derives its field access once and picks any provider its fields satisfy, without an interface per greeter. The
extra `age` and `email` do not matter, and `Member` has the fields for both providers, so its table decides:

```rust
#[derive(HasField)]
pub struct Person { pub name: String }

#[derive(HasField)]
pub struct PersonWithAge { pub name: String, pub age: u8 }

#[derive(HasField)]
pub struct FormalPerson { pub salutation: String, pub last_name: String }

#[derive(HasField)]
pub struct FormalPersonWithEmail { pub salutation: String, pub last_name: String, pub email: String }

#[derive(HasField)]
pub struct Member { pub name: String, pub salutation: String, pub last_name: String }

delegate_components! { Person                { GreeterComponent: GreetHello } }
delegate_components! { PersonWithAge         { GreeterComponent: GreetHello } }
delegate_components! { FormalPerson          { GreeterComponent: GreetFormally } }
delegate_components! { FormalPersonWithEmail { GreeterComponent: GreetFormally } }
delegate_components! { Member                { GreeterComponent: GreetFormally } } // either would do

check_components! { Person { GreeterComponent } }
check_components! { PersonWithAge { GreeterComponent } }
check_components! { FormalPerson { GreeterComponent } }
check_components! { FormalPersonWithEmail { GreeterComponent } }
check_components! { Member { GreeterComponent } }
```

```rust
let person = Person { name: "Ada".to_owned() };
let formal = FormalPerson { salutation: "Dr.".to_owned(), last_name: "Lovelace".to_owned() };

println!("{}", person.greet()); // Hello, Ada!
println!("{}", formal.greet()); // Good day, Dr. Lovelace.
```

[Type-level tables](/docs/concepts/type-level-tables#a-table-and-its-entries) builds the same kind of table in plain
Rust, [Consumer and provider traits](/docs/concepts/consumer-and-provider-traits#how-a-call-finds-its-provider) traces
the call through it, and
[Impl-side dependencies](/docs/concepts/impl-side-dependencies#providers-with-different-requirements) shows providers
with different requirements serving one interface.

Wiring `Person` to `GreetFormally` is the mistake that printed `undefined` in JavaScript and threw in Python. The check
rejects it when the program is built:

```rust
#[derive(HasField)]
pub struct Person { pub name: String }

delegate_components! { Person { GreeterComponent: GreetFormally } }

// error[E0277]: the trait bound `Person: CanUseComponent<GreeterComponent>` is not satisfied
check_components! { Person { GreeterComponent } }
```

[`cargo cgp check`](/docs/tooling/cargo-cgp/check) reports it as "`[CGP-E001]` missing fields `salutation` and
`last_name` on `Person`", with the chain from `CanGreet` through `GreetFormally` to both fields. A wiring entry alone
checks nothing: the check, or a call to `greet`, makes the compiler verify the provider's requirements, as
[Checking your wiring](/docs/concepts/check-traits#writing-a-check-trait) explains.

| Approach | A greeter reads a field by | Each context declares | The wrong greeter |
| --- | --- | --- | --- |
| JavaScript | Its name, at runtime | Nothing | Prints `undefined` |
| Python | Its name, at runtime | Nothing | `AttributeError` when it runs |
| CGP | Its name, as a type | `#[derive(HasField)]` | A compile error once used or checked |

A context without an entry fails the same check, where JavaScript found an object without `greet` only when the call
ran:

```rust
#[derive(HasField)]
pub struct Stranger {
    pub name: String,
}

// error[E0277]: the trait bound `Stranger: CanUseComponent<GreeterComponent>` is not satisfied
check_components! { Stranger { GreeterComponent } }
```

`cargo cgp check` reports "`[CGP-E001]` missing wiring for `GreeterComponent` on `Stranger`";
[Reading the errors with cargo-cgp](/docs/concepts/check-traits#reading-the-errors-with-cargo-cgp) walks through such
reports.

### A chain walked by the compiler

An aggregate provider is a wiring table that other tables can name, so it can play a prototype's part. Here `Person`
delegates its greeter to `PersonPrototype` in place of its direct entry above, as `person` asks `personPrototype`:

```rust
delegate_components! {
    new PersonPrototype {
        GreeterComponent: GreetHello,
    }
}

#[derive(HasField)]
pub struct Person {
    pub name: String,
}

delegate_components! {
    Person {
        GreeterComponent: PersonPrototype,
    }
}

check_components! { Person { GreeterComponent } }
```

```rust
let person = Person { name: "Ada".to_owned() };
println!("{}", person.greet()); // Hello, Ada!: GreetHello reads Person's name
```

| In JavaScript | In CGP |
| --- | --- |
| `personPrototype = { greet() { ... } }` | `new PersonPrototype { GreeterComponent: GreetHello }` |
| `person = Object.create(personPrototype)` | `Person { GreeterComponent: PersonPrototype }` |
| `this` | The context, `Person` at every step |

The lookup has the shape of a [prototype chain](/docs/reference/glossary#prototype-chain), walked by the compiler. The
two lookups differ in reach and in time. A JavaScript prototype answers every property the object lacks, while a CGP
table delegates each component it names. And a JavaScript prototype can change while the program runs, while a CGP
table is fixed when the program is built. `PersonPrototype` is not a context itself, so the check runs on `Person`, as
[Aggregate providers](/docs/concepts/aggregate-providers#checking-a-bundle-as-a-context) explains;
[Delegating through a bundle](/docs/concepts/aggregate-providers#delegating-through-a-bundle) follows the call through
it, and [Type-level tables](/docs/concepts/type-level-tables#prototype-chains) builds the chain in plain Rust.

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
refactoring code". Rust's trait objects keep compile-time checks, under the
[dyn-compatibility rules](https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility).

CGP moves the choice into compilation and pays for it in declarations, wiring, and compile-time work. Static wiring
cannot discover plugins, replace a provider on a live value, or handle an undeclared operation. A lookup that needs
its own answer overflows the trait solver, as the cycle on
[Type-level tables](/docs/concepts/type-level-tables#what-it-costs) shows. Reading fields by name has costs
of its own, as [Implicit arguments](/docs/concepts/implicit-arguments#what-it-costs) states: renaming a field breaks
the providers that read it, the struct does not list those providers, and Rust cannot tell whether two fields with the
same name and type mean the same thing. CGP's raw diagnostics expose generated traits and types;
[`cargo cgp check`](/docs/tooling/cargo-cgp/check) leads with the root cause for the classes it recognizes, and the
tool does not yet reshape every class. The [Modularity Hierarchy](/docs/concepts/modularity-hierarchy) compares these
costs with ordinary traits, generics, and trait objects.

## Where runtime dispatch is the better choice

Runtime dispatch fits implementations chosen while the program runs: a collection of values of different types,
services selected from configuration, plugins, and behavior changed on a live object. An enum fits a small closed set
of cases. Plugin loading also needs a way to load code and agree on an interface, which a vtable alone does not
provide. Runtime field access also reaches types the program does not own. CGP reads a field only where the context
derives `HasField`, and the orphan rule rejects that implementation for a type from another crate, so such a type
needs a local wrapper that holds its fields. Java's reflection and dynamic languages read the fields of objects whose
classes the program does not own. CGP's wiring fits choices known when the program is built, where reusable
providers justify the tables, and a CGP context can hold `dyn Trait` values for the rest.

## What to expect that differs

These follow from CGP resolving its lookup at compile time:

- **A direct call:** the running program needs neither a wiring table nor a lookup; the provider's own work still
  runs, and a static call is not guaranteed to inline.
- **Answer or delegate:** a context either delegates a component or implements it, never both, because two
  implementations that could both apply break [coherence](/docs/reference/glossary#coherence).
- **One key per component:** each component's marker type, such as `GreeterComponent`, is the key its blanket
  implementation reads, which lets that implementation coexist with every provider.
- **The original context:** the chain passes the context through every step, so the provider receives the value the
  method was called on.
- **Compile-time failures:** once the component is used or checked, a missing method or field is a compile error.

## Where to go next

These pages go further:

- [Type-level tables](/docs/concepts/type-level-tables): Tables and the prototype chain in plain Rust.
- [Consumer and provider traits](/docs/concepts/consumer-and-provider-traits): How a call reaches its provider.
- [Implicit arguments](/docs/concepts/implicit-arguments): Fields read by type-level names.
- [Impl-side dependencies](/docs/concepts/impl-side-dependencies): Requirements that stay with the provider.
- [Checking your wiring](/docs/concepts/check-traits): Where a missing field or entry is reported.
- [Aggregate providers](/docs/concepts/aggregate-providers): A shared table in the chain.
- [Row polymorphism](./row-polymorphism.md): Structural interfaces and field requirements.
- [Reflection](./reflection.md): Inspecting data and types at compile time or runtime.

## Sources

The CGP and Rust snippets were compiled against `cgp` 0.8.0 and rustc 1.100.0 in the site's verification crate, with
a `check_components!` assertion per wired context. The other snippets ran as shown, with the Go snippet's `package` and
`import` lines restored, on Node 25.4.0, Python 3.14.10, OpenJDK 25.0.5, and Go 1.27.4.

- [*Dynamic dispatch* (Wikipedia)](https://en.wikipedia.org/wiki/Dynamic_dispatch): late binding and message sends.
- [MDN, *Property accessors*](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Property_accessors),
  [MDN, `Object.create`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Object/create),
  and [MDN, `this`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/this): objects as
  dictionaries, prototypes, and the receiver.
- [ECMAScript, *Ordinary and exotic objects*](https://tc39.es/ecma262/multipage/ordinary-and-exotic-objects-behaviours.html):
  prototype lookup.
- [Python, *Data model*](https://docs.python.org/3/reference/datamodel.html#instance-methods),
  [*Descriptor guide*](https://docs.python.org/3/howto/descriptor.html),
  [`getattr`](https://docs.python.org/3/library/functions.html#getattr), and the
  [glossary](https://docs.python.org/3/glossary.html#term-duck-typing): methods, attribute lookup, and duck typing.
- [Lieberman, *Using Prototypical Objects to Implement Shared Behavior in Object-Oriented Systems* (OOPSLA 1986)](https://web.media.mit.edu/~lieber/Lieberary/OOP/Delegation/Delegation.html):
  delegation.
- [Hölzle, Chambers, and Ungar, ECOOP '91](https://bibliography.selflanguage.org/pics.html) and
  [V8, *Maps (Hidden Classes)*](https://v8.dev/docs/hidden-classes): inline caches.
- [The Java Virtual Machine Specification](https://docs.oracle.com/javase/specs/) and
  [JEP 512](https://openjdk.org/jeps/512): method selection and compact source files.
- [The Rust Reference, *Trait object types*](https://doc.rust-lang.org/reference/types/trait-object.html): trait
  objects and their vtables.
- [Russ Cox, *Go Data Structures: Interfaces*](https://research.swtch.com/interfaces) and the
  [Go specification](https://go.dev/ref/spec): itabs and interface satisfaction.
- [Itanium C++ ABI](https://itanium-cxx-abi.github.io/cxx-abi/abi.html): the vtable layout.
- [Julia manual, *Methods*](https://docs.julialang.org/en/v1/manual/methods/): multiple dispatch.
- [2024 Typed Python survey](https://engineering.fb.com/2024/12/09/developer-tools/typed-python-2024-survey-meta/):
  why developers add type hints.

---

*An AI agent wrote this page using the CGP knowledge base. Its CGP code was verified against the library's source,
and its other snippets against the toolchains named in Sources. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
