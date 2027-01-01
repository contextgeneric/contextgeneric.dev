---
title: 'Represent a program as Rust types'
sidebar_label: 'Type-level DSLs'
sidebar_position: 5
slug: /concepts/type-level-dsls
description: 'How Rust types can represent a program, how providers give each syntax form meaning, and how the compiler resolves a whole expression through wiring.'
---

# Type-level DSLs

The calculation `(2 + 3) * 4` can be written as a Rust type. Three structs are enough, one for each
kind of expression:

```rust
pub struct Literal<const N: u64>;
pub struct Add<Left, Right>(pub PhantomData<(Left, Right)>);
pub struct Multiply<Left, Right>(pub PhantomData<(Left, Right)>);

type Program = Multiply<Add<Literal<2>, Literal<3>>, Literal<4>>;
```

`Program` does not calculate anything. With [Context-Generic Programming (CGP)](/docs/), a
[context](/docs/reference/glossary#context) says what each of the structs means, by a
[provider](/docs/reference/glossary#provider) for each. One context calculates the value of
`Program`, and another can print it.

A small language of this kind is called a **type-level DSL**, for domain-specific language. The
compiler puts the providers together, and the finished program contains no interpreter.

## Programs as types

The nesting of the types describes the order of the calculation. The structs
form the language's **abstract syntax**, leaving providers to decide what the expression means. One
interpreter can calculate its value while another formats the same expression as text.

As the language grows, its syntax can include type-level collections and strings too.
[`Product!`](/docs/reference/macros/product) can describe a sequence of pipeline stages, while
[`Symbol!`](/docs/reference/macros/symbol) places a string in a type position. These types fix the
program's structure without preventing its handlers from receiving runtime input values.

## Interpreting syntax with providers

A provider implements one syntax form and asks the context to interpret its subexpressions.
This addition provider assumes the `CanCompute` consumer trait, the `Computer` provider trait,
and its `ComputerComponent` key are imported from `cgp::extra::handler`:

```rust
#[cgp_impl(new EvalAdd)]
#[uses(CanCompute<Left, (), Output = u64>, CanCompute<Right, (), Output = u64>)]
impl<Left, Right> Computer<Add<Left, Right>, ()> {
    type Output = u64;

    fn compute(&self, _code: PhantomData<Add<Left, Right>>, _input: ()) -> u64 {
        self.compute(PhantomData::<Left>, ()) + self.compute(PhantomData::<Right>, ())
    }
}
```

The bounds let `EvalAdd` handle any `Add<Left, Right>` whose operands the context can compute as
`u64`. The addition provider asks the context for those results rather than selecting their
providers itself. This leaves each operand free to use syntax introduced elsewhere, including by
another crate.

The context assembles an interpreter by selecting a provider for each syntax form. This fragment
assumes an `Interpreter` context, matching `EvalLiteral` and `EvalMultiply` providers, and an import
of `ComputerComponent`:

```rust
delegate_components! {
    Interpreter {
        open ComputerComponent;

        <const N: u64> @ComputerComponent.Literal<N>.(): EvalLiteral,
        <Left, Right> @ComputerComponent.Add<Left, Right>.(): EvalAdd,
        <Left, Right> @ComputerComponent.Multiply<Left, Right>.(): EvalMultiply,
    }
}
```

The generic entries let this small table cover nested expressions. In particular, the addition
entry applies to any `Add<Left, Right>` with unit input once its provider requirements hold.
The complete `Program` can then run through the same consumer method used for other computations:

```rust
Interpreter.compute(PhantomData::<Program>, ())   // 20
```

## What the compiler resolves

Rust resolves provider selection recursively through the program type. For `Program`, it checks
that multiplication can compute its operands, that addition can compute its operands, and that
each literal has an implementation. The resulting calls use static dispatch without a runtime
syntax-tree lookup or interpreter dispatch loop.

Resolving those calls does not execute their bodies. `compute` is an ordinary function rather than
a `const fn`, so type checking does not evaluate its arithmetic. The optimizer may fold this
constant example, but the DSL makes no such guarantee. If a provider performs I/O or processes a
runtime input, that work happens when the program runs.

## Alternative interpretations

With the syntax represented independently, another context can interpret the same program by
pretty-printing it or estimating its cost instead of evaluating it. Each interpretation needs
providers whose input and output types fit together, but it can leave the program type unchanged.

The same separation lets an independent crate introduce another marker and a provider for it.
A context then includes the new syntax through wiring, without changing the base language's source.
Because `EvalAdd` asks only for computations with compatible outputs, the new form can become one
of its operands as soon as it meets those requirements. This is how the design addresses the
syntax-extension side of the expression problem, which the [expression
interpreter](/docs/projects/cgp-examples/expression) explains.

To reuse the interpreter's wiring, a namespace can package its shared entries and a child can
add entries for new forms. Replacing an interpretation requires more planning: under the
[namespace rule](../sharing-wiring/namespaces.md#overriding-a-bound-entry), a child cannot replace an
inherited binding. Any path whose provider should vary must remain open in the shared base.

## An optional surface syntax

A procedural macro can make programs easier to write by translating syntax into the same marker
types. For example, it might turn a pipeline expression into nested types or a string literal into
`Symbol!`. Interpretation remains in the providers, so handwritten types and macro-generated types
use the same implementations.

Because the macro only translates syntax, changing a provider's behavior need not change the
macro. A sufficiently generic surface syntax may also accept new fragments as they are introduced.
New grammatical forms can still require parser or macro changes, however; representing the program
as types does not by itself make every syntax extension automatic.

## What it costs

The program's type structure must be known at compile time. Runtime inputs and branches inside
providers are possible, but an arbitrary script loaded from a file cannot become a new Rust type
inside the running binary. Such a script needs a runtime interpreter or a separate compilation step.

Nesting those types also nests the requirements Rust must resolve. A missing wiring entry or an
incompatible operand output can therefore produce a long error through several provider layers.
Checking smaller expressions before combining them helps narrow down which requirement failed.

Each concrete program and interpretation also gives the compiler bounds to resolve and code to
generate. Larger programs or more interpretations can increase compilation time and code size.
Fixed build pipelines and protocol descriptions may justify that cost through reuse and extensibility.
For a few fixed computations without that need, direct Rust functions are easier to maintain.

## Where to go next

- [Handlers](./handlers.md) explains the code and the input of a computation.
- [Namespaces](../sharing-wiring/namespaces.md) shows how another crate can extend a shared table.
- *In practice:* [Hypershell](/docs/projects/hypershell/) is a language for shell scripts that is
  built in this way.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
