# Symbolic math lab

Why make a canonical form? If a polynomial is represented by a list of input terms, reordering those terms or splitting one coefficient can change the list without changing the polynomial. Instead, store one nonzero coefficient per exponent, in ascending exponent order. An empty list means zero. This gives exact equality for the univariate integer polynomial fragment, not for arbitrary symbolic expressions with division, radicals, or branch cuts.

[Python](symbolic.py) · [Rust](symbolic.rs)

```sh
python3 examples/symbolic.py
rustc --edition=2021 examples/symbolic.rs -o /tmp/paip-symbolic
/tmp/paip-symbolic
rustc --edition=2021 --test examples/symbolic.rs -o /tmp/paip-symbolic-test
/tmp/paip-symbolic-test
```

```text
dual-oracle comparisons: 36905
canonical terms: [(0, 5), (2, 3)]
derivative terms: [(1, 6)]
```

A term is (degree, coefficient). The demo combines 4x² and −x² and deletes 3x − 3x. The derivative of 5 + 3x² is 6x. The implementation uses the power rule term by term; the separate oracle does not call normalization or differentiation. Starting from (coefficient, 0), it multiplies by the pair (x, 1) repeatedly, propagating value and slope by the product rule. It runs on raw term lists, including zero coefficients and duplicate exponents.

The check enumerates all 7,381 lists of length zero through four from nine degree/coefficient choices. Each list gets five exact value-and-slope comparisons; it also checks that normalizing twice and reversing the original list do not change the normalized result. This is exhaustive only within the stated bounds. The Rust implementation uses fixed-width integers, so keep inputs small; use checked arithmetic or big integers for a larger tool.

**Try it:** Add more terms at degree zero. They may change the value but cannot change any derivative coefficient. Then add two terms with the same nonzero exponent and opposite coefficients: neither the value nor the slope should change.
