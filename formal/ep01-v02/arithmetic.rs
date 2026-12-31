//! Synthetic signed coefficients. Mutations act on formula positions before export.
use crate::{Input, MIXED, Output, check, pilot};
const NAMES: [&str; 5] = ["I", "G", "F", "L", "K"];
const BASIS: [(Input, Output); 4] = [
    ([1, 0, 0, 0], [-1, -1, 0, 0, -1]),
    ([0, 1, 0, 0], [1, 0, 0, 1, 0]),
    ([0, 0, 1, 0], [0, 1, -1, 0, 0]),
    ([0, 0, 0, 1], [0, 0, 1, -1, 1]),
];
const REGRESSION: [(Input, Output); 3] = [
    ([-2, 3, 0, 1], [5, 2, 1, 2, 3]),
    ([-2, 3, 1, 0], [5, 3, -1, 3, 2]),
    ([0, 6, 1, 3], [6, 1, 2, 3, 3]),
];

#[derive(Clone, Copy, Debug)]
enum Change {
    Clean,
    Exchange(usize, usize),
    Reverse,
    Double,
    WrongL,
}

fn export(d: Input, change: Change) -> String {
    let mut y = pilot::evaluate(d);
    match change {
        Change::Clean => (),
        Change::Exchange(a, b) => y.swap(a, b),
        Change::Reverse => y = y.map(|v| -v),
        Change::Double => y = y.map(|v| 2 * v),
        Change::WrongL => y[3] = -y[3],
    }
    let [i, g, f, l, k] = y;
    format!("I={i},G={g},F={f},L={l},K={k}")
}

// No producer reconciliation helper is used to determine the rejection.
fn inspect(d: Input, expected: Output, change: Change) -> (Output, u8, [bool; 3]) {
    let line = export(d, change);
    let mut fields = line.split(',');
    let mut wrong = 0;
    let y = std::array::from_fn(|j| {
        let (name, raw) = fields.next().unwrap().split_once('=').unwrap();
        assert_eq!(name, NAMES[j]);
        let v = raw.parse::<i128>().unwrap();
        if v != expected[j] {
            wrong |= 1 << j;
        }
        v
    });
    assert!(fields.next().is_none());
    let [i, g, f, l, k] = y;
    let ids = [i - l == f + g, k - f == g, i == l + k];
    assert_eq!(pilot::reconciles(y), ids == [true; 3]);
    (y, wrong, ids)
}

fn rows(mask: u8) -> Vec<&'static str> {
    (0..5)
        .filter(|j| mask & (1 << j) != 0)
        .map(|j| NAMES[j])
        .collect()
}

fn mutation(change: Change, expected_mask: u8, preserved: &str) {
    let mut wrong = 0;
    let mut first = None;
    for (index, (d, expected)) in BASIS.into_iter().enumerate() {
        let (v, mask, _) = inspect(d, expected, change);
        if mask != 0 && first.is_none() {
            let j = mask.trailing_zeros() as usize;
            first = Some((index, NAMES[j], expected[j], v[j]));
        }
        wrong |= mask;
    }
    check(
        &format!("{change:?} basis mismatch first=(input,row,reference,observed) {first:?}"),
        rows(expected_mask),
        rows(wrong),
        preserved,
    );
    for (j, (d, expected)) in MIXED.into_iter().enumerate() {
        let (got, mask, ids) = inspect(d, expected, change);
        match change {
            Change::Exchange(a, b) => {
                let mut sorted = got;
                sorted.sort();
                let mut before = expected;
                before.sort();
                assert_eq!(sorted, before);
                assert_eq!((got[a], got[b]), (expected[b], expected[a]));
                if (a, b) == (1, 3) {
                    assert!(ids[0]);
                    if j == 0 {
                        assert_eq!(got, [9, 8, -4, 5, 1]);
                    }
                }
            }
            Change::WrongL => {
                assert_eq!(ids, [false, true, false]);
                assert_eq!(got[3], -expected[3]);
            }
            Change::Reverse => {
                assert!(ids.iter().all(|&v| v));
                assert_eq!(got.map(|v| -v), expected);
            }
            Change::Double => {
                assert!(ids.iter().all(|&v| v));
                assert_eq!(got, expected.map(|v| v * 2));
            }
            Change::Clean => unreachable!(),
        }
        check(
            &format!(
                "{change:?} M{} {d:?} reference={expected:?} output={got:?} identities={ids:?}",
                j + 1
            ),
            rows(expected_mask),
            rows(mask),
            preserved,
        );
    }
}

pub fn run() {
    for (d, expected) in BASIS.into_iter().chain(MIXED).chain(REGRESSION) {
        let (got, mask, ids) = inspect(d, expected, Change::Clean);
        check(
            &format!("clean {d:?}"),
            expected,
            got,
            "exact signed export",
        );
        assert_eq!((mask, ids), (0, [true; 3]));
    }
    for a in 0..5 {
        for b in a + 1..5 {
            mutation(
                Change::Exchange(a, b),
                (1 << a) | (1 << b),
                if (a, b) == (1, 3) {
                    "same inputs, multiset and G+F+L"
                } else {
                    "same inputs and multiset"
                },
            );
        }
    }
    mutation(Change::Reverse, 31, "identities and magnitudes");
    mutation(Change::Double, 31, "identities and signs");
    mutation(Change::WrongL, 8, "K=G+F");
}
