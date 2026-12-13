//! Small-integer univariate polynomial canonicalization.
use std::collections::BTreeMap;
type Term = (u32, i64);

fn normalize(terms: &[Term]) -> Vec<Term> {
    let mut totals = BTreeMap::new();
    for &(degree, coefficient) in terms {
        *totals.entry(degree).or_insert(0) += coefficient;
    }
    totals.into_iter().filter(|&(_, c)| c != 0).collect()
}

fn derivative(poly: &[Term]) -> Vec<Term> {
    poly.iter().filter(|&&(d, _)| d != 0)
        .map(|&(d, c)| (d - 1, i64::from(d) * c)).collect()
}

fn evaluate(poly: &[Term], x: i64) -> i64 {
    poly.iter().map(|&(d, c)| c * x.pow(d)).sum()
}

fn dual_oracle(raw: &[Term], x: i64) -> (i64, i64) {
    let (mut value, mut slope) = (0, 0);
    for &(d, c) in raw {
        let (mut v, mut s) = (c, 0);
        for _ in 0..d {
            (v, s) = (v * x, s * x + v);
        }
        value += v;
        slope += s;
    }
    (value, slope)
}

fn check() -> usize {
    let mut count = 0;
    for len in 0..=4 {
        for mut word in 0..9_usize.pow(len) {
            let mut raw = Vec::new();
            for _ in 0..len {
                let symbol = word % 9;
                raw.push(((symbol / 3) as u32, (symbol % 3) as i64 - 1));
                word /= 9;
            }
            let poly = normalize(&raw);
            assert_eq!(normalize(&poly), poly);
            assert_eq!(normalize(&raw.iter().rev().copied().collect::<Vec<_>>()), poly);
            let prime = derivative(&poly);
            for x in -2..=2 {
                assert_eq!((evaluate(&poly, x), evaluate(&prime, x)), dual_oracle(&raw, x));
                count += 1;
            }
        }
    }
    count
}

fn main() {
    let p = normalize(&[(2, 4), (0, 5), (1, 3), (2, -1), (1, -3)]);
    println!("dual-oracle comparisons: {}", check());
    println!("canonical terms: {p:?}");
    println!("derivative terms: {:?}", derivative(&p));
}

#[test]
fn exhaustive_small_polynomials() {
    assert_eq!(check(), 36_905);
    assert_eq!(derivative(&normalize(&[(2, 4), (2, -1), (0, 5)])), [(1, 6)]);
}
