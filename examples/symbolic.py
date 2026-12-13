"""Exact univariate polynomial normal form and derivative (toy integers)."""
from collections import defaultdict
from itertools import product

def normalize(terms):
    totals = defaultdict(int)
    for degree, coefficient in terms:
        if degree < 0:
            raise ValueError("negative exponent")
        totals[degree] += coefficient
    return tuple((d, c) for d, c in sorted(totals.items()) if c)

def derivative(poly):
    return tuple((d - 1, d * c) for d, c in poly if d)

def evaluate(poly, x):
    return sum(c * x**d for d, c in poly)

def dual_oracle(raw, x):
    # Multiply (value, slope) by (x, 1) once for each factor.
    value = slope = 0
    for degree, coefficient in raw:
        v, s = coefficient, 0
        for _ in range(degree):
            v, s = v * x, s * x + v
        value += v
        slope += s
    return value, slope

def check():
    alphabet = tuple(product(range(3), (-1, 0, 1)))
    count = 0
    for length in range(5):
        for raw in product(alphabet, repeat=length):
            poly = normalize(raw)
            assert normalize(poly) == normalize(reversed(raw)) == poly
            prime = derivative(poly)
            for x in range(-2, 3):
                assert (evaluate(poly, x), evaluate(prime, x)) == dual_oracle(raw, x)
                count += 1
    return count

def main():
    forms = normalize([(2, 4), (0, 5), (1, 3), (2, -1), (1, -3)])
    print(f"dual-oracle comparisons: {check()}")
    print(f"canonical terms: {list(forms)}")
    print(f"derivative terms: {list(derivative(forms))}")

if __name__ == "__main__":
    main()
