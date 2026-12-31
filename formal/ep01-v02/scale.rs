//! Synthetic endpoint units and assigned support. Never compare rounded displays.
use crate::{MIXED, check, pilot};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Rate {
    raw: i128,
    assigned: i128,
    horizon: i128,
    factor: i128,
}

impl Rate {
    fn exact(self) -> Option<(i128, i128)> {
        if self.assigned <= 0 || self.horizon <= 0 {
            return None;
        }
        Some((
            self.raw.checked_mul(self.factor)?,
            self.assigned.checked_mul(self.horizon)?,
        ))
    }
}

fn discrepancies(actual: Rate, wanted: Rate) -> Vec<&'static str> {
    let mut errors = Vec::new();
    if actual.raw != wanted.raw {
        errors.push("numerator")
    }
    if actual.assigned != wanted.assigned {
        errors.push("support")
    }
    if actual.horizon != wanted.horizon {
        errors.push("horizon")
    }
    if actual.factor != wanted.factor {
        errors.push("factor")
    }
    errors
}

fn reject(name: &str, clean: Rate, changed: Rate, faults: Vec<&str>, preserved: &str) {
    let (a, b) = clean.exact().unwrap();
    let (c, d) = changed.exact().unwrap();
    if changed.raw != clean.raw || clean.raw == 0 {
        assert_eq!(a.checked_mul(d).unwrap(), c.checked_mul(b).unwrap());
    } else {
        assert_ne!(a.checked_mul(d).unwrap(), c.checked_mul(b).unwrap());
    }
    check(
        &format!("{name} {clean:?} -> {changed:?}"),
        faults,
        discrepancies(changed, clean),
        preserved,
    );
}

pub fn run() {
    let [a, b] = MIXED.map(|(d, _)| {
        let values = pilot::evaluate(d);
        assert!(pilot::reconciles(values));
        values[0]
    });
    let n = 20;
    let make = |raw, assigned, horizon| Rate {
        raw,
        assigned,
        horizon,
        factor: 100,
    };
    let records = [
        make(a, n, 1),
        make(b, n, 1),
        make(a + b, 2 * n, 1),
        make(a - b, n, 1),
        make(4096, n, 4096),
        make(0, n, 4096),
    ];
    let oracle = [
        ("M1", 9, 20, 1, 45),
        ("M2", -13, 20, 1, -65),
        ("pooled", -4, 40, 1, -10),
        ("difference", 22, 20, 1, 110),
        ("lifetime", 4096, 20, 4096, 5),
        ("zero lifetime contrast", 0, 20, 4096, 0),
    ];
    for (v, (label, raw, assigned, horizon, points)) in records.into_iter().zip(oracle) {
        assert!(
            discrepancies(
                v,
                Rate {
                    raw,
                    assigned,
                    horizon,
                    factor: 100
                }
            )
            .is_empty()
        );
        let (num, den) = v.exact().unwrap();
        check(
            &format!("clean {label} {v:?} points={points}"),
            points * den,
            num,
            "exact scale",
        );
    }
    let [first, _, pooled, difference, life, zero] = records;
    let same = "unchanged raw counts, coefficients and identities";
    reject(
        "pooled N",
        pooled,
        Rate {
            assigned: n,
            ..pooled
        },
        vec!["support"],
        same,
    );
    reject(
        "builder difference 2N",
        difference,
        Rate {
            assigned: 2 * n,
            ..difference
        },
        vec!["support"],
        same,
    );
    reject(
        "survivors",
        first,
        Rate {
            assigned: 17,
            ..first
        },
        vec!["support"],
        same,
    );
    reject(
        "survivor divisor with zero contrast",
        zero,
        Rate {
            assigned: 17,
            ..zero
        },
        vec!["support"],
        same,
    );
    for v in [life, zero] {
        reject(
            "omit lifetime divisor",
            v,
            Rate { horizon: 1, ..v },
            vec!["horizon"],
            same,
        );
    }
    reject(
        "double scale",
        first,
        Rate {
            factor: 200,
            ..first
        },
        vec!["factor"],
        same,
    );
    reject(
        "double both",
        first,
        make(a * 2, 2 * n, 1),
        vec!["numerator", "support"],
        "unchanged fraction",
    );
    check(
        "zero support",
        None,
        make(0, 0, 1).exact(),
        "zero numerator",
    );
    check(
        "negative support",
        None,
        make(9, -20, 1).exact(),
        "unchanged numerator",
    );
    check(
        "numerator overflow",
        None,
        make(i128::MAX, n, 1).exact(),
        "positive support",
    );
    check(
        "divisor overflow",
        None,
        make(1, i128::MAX, 4096).exact(),
        "positive support",
    );
    check(
        "fractional point",
        Some((100, 3)),
        make(1, 3, 1).exact(),
        "no truncation",
    );
}
