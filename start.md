# Start here

These programs make choices that a reader can inspect: which structure represents an input, which rule can act on it, and how the interpreter searches among alternatives. The point of porting selected ideas isn’t to hide Lisp. It’s to find which parts depend on Lisp’s conventions and which survive in a Python list or a Rust enum.

![Represent, transform, test](images/symbolic-loop.svg)

## Pattern matching lab

Compare two ways to test a pattern with anonymous variable-length spans. The [pattern lab](examples/pattern.md) uses dynamic programming to share work and compares it against an oracle that enumerates segment lengths.

[Python pattern matching](examples/pattern.py) · [Rust pattern matching](examples/pattern.rs)

## Symbolic math lab

A canonical representation can turn algebraic equality into data comparison within a stated domain. The [symbolic math lab](examples/symbolic.md) combines like terms and compares symbolic derivatives to independently propagated value/slope pairs.

[Python symbolic math](examples/symbolic.py) · [Rust symbolic math](examples/symbolic.rs)

## Routes through the book

- For the language mechanics, start at [Chapter 1](chapters/01.md) and compare lexical scope and tail positions in [Chapter 22](chapters/22.md).
- For a concrete sequence, read [matching](chapters/05.md), [rewriting](chapters/08.md), and [canonical forms](chapters/15.md).
- For reasoning engines, compare [interpreting relational rules](chapters/11.md) with [compiling them](chapters/12.md).
