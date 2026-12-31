//! Synthetic EP-01 verification only. No simulator, data inputs, seeds or inference run.
#![forbid(unsafe_code)]

mod arithmetic;
mod inference;
mod linkage;
mod scale;

type Input = [i128; 4];
type Output = [i128; 5];

// Verbatim, digest-pinned excerpts prepared in an empty external directory.
mod pilot {
    include!(env!("EP01_FORMULAS"));
    pub fn evaluate(d: super::Input) -> super::Output {
        coordinates(d)
    }
    pub fn reconciles(y: super::Output) -> bool {
        balances(y)
    }
}

// The expectations are literal, separately reviewed entries from 9740d1d.
const MIXED: [(Input, Output); 2] = [
    ([-2, 7, 3, -1], [9, 5, -4, 8, 1]),
    ([5, -8, -2, 2], [-13, -7, 4, -10, -3]),
];

/// Print only after verifying the expected rejection. Unexpected failures abort the suite.
fn check<T: std::fmt::Debug + PartialEq>(name: &str, expected: T, actual: T, invariant: &str) {
    println!("SYNTHETIC | {name} | required={expected:?} observed={actual:?} | {invariant}");
    assert_eq!(actual, expected, "{name}");
}

fn main() {
    println!("SYNTHETIC EP-01 v0.2 | finite checks only | order I G F L K");
    arithmetic::run();
    scale::run();
    linkage::run();
    inference::run();
    println!("PASS synthetic EP-01 v0.2 | study correspondence pending");
}
