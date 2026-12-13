# Segment matching without revisiting equivalent search states

A literal consumes one equal symbol, `?` consumes exactly one, and `*` consumes any number, including zero. These are anonymous wildcards over an ASCII toy alphabet, not ELIZA’s named segment variables or a full dialogue engine.

[Python](pattern.py) · [Rust](pattern.rs)

```sh
python3 examples/pattern.py
rustc --edition=2021 examples/pattern.rs -o /tmp/paip-pattern
/tmp/paip-pattern
rustc --edition=2021 --test examples/pattern.rs -o /tmp/paip-pattern-test
/tmp/paip-pattern-test
```

```text
pattern/word pairs: 85995
a*?b with aabb: true
a*?b with ab: false
```

At each step, cell j answers whether the consumed pattern matches the first j input symbols. For a star, either skip it using the previous row or extend it from the current row's previous column. This uses time proportional to the product of the lengths and two rows of memory. The independent oracle instead enumerates every possible tuple of segment lengths before checking literal positions. It verifies all 1,365 patterns of length at most five over four tokens and 63 words of length at most five over two symbols.

**Why not just store a Boolean when variables have names?** Two paths can reach the same pair of offsets with different bindings. If later occurrences must reuse those bindings, the matcher's state must distinguish them.
