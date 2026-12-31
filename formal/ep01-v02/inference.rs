//! Isolated compatibility check of existing Stage 21 helpers on synthetic inputs only.
//! Each 2-panel selection is literal. No RNG, allocation or prospective inference.
use crate::check;
mod inherited {
    include!(env!("EP01_INFERENCE"));

    pub fn q(counts: [[i64; 2]; 2], draw: &[u8]) -> f64 {
        // Only the Q column is examined. No constructed cell is a study outcome.
        let panels = counts.map(|[r, s]| [[20, r, s, 20, 20, 0, 0, 0]; 4]);
        arm(combined(&panels, draw)[0])[9]
    }
    pub fn filtered(v: &mut Vec<f64>) -> [f64; 2] {
        let [lo, hi, _, _] = limits(v);
        [lo, hi]
    }
    pub fn classify(bounds: [f64; 2]) -> &'static str {
        verdict(bounds, 0.5)
    }
}

#[derive(Debug, PartialEq)]
struct Support {
    point: Option<f64>,
    missing: usize,
    interval: Option<[f64; 2]>,
}

fn compare_support(
    name: &str,
    panels: [[i64; 2]; 2],
    indices: [[u8; 2]; 3],
    expected: Support,
    legacy: Option<[f64; 2]>,
) {
    let point = inherited::q(panels, &[0, 1]);
    let mut draws = indices.map(|pair| inherited::q(panels, &pair)).to_vec();
    let missing = draws.iter().filter(|v| !v.is_finite()).count();
    let details = format!("{name} R/S={panels:?} indices={indices:?} draws={draws:?}");
    let bounds = inherited::filtered(&mut draws);
    assert_eq!(draws.len() + missing, 3);
    let filtered = bounds.iter().all(|x| x.is_finite()).then_some(bounds);
    check(
        &format!("{details} inherited"),
        legacy,
        filtered,
        "finite draws retained",
    );
    let mut strict = Support {
        point: point.is_finite().then_some(point),
        missing,
        interval: if missing == 0 && point.is_finite() {
            filtered
        } else {
            None
        },
    };
    check(
        &format!("{name} strict"),
        &expected,
        &strict,
        "all three draws accounted for",
    );
    if missing > 0 && filtered.is_some() {
        strict.interval = filtered;
        assert_eq!(
            (expected.point, expected.missing),
            (strict.point, strict.missing)
        );
        check(
            "reject interval after dropping undefined draw",
            false,
            strict == expected,
            "point and missing count preserved",
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Flags {
    positive: bool,
    superior: bool,
    equivalent: bool,
}
fn flags([lo, hi]: [f64; 2]) -> Flags {
    assert!(lo.is_finite() && hi.is_finite() && lo <= hi);
    Flags {
        positive: lo > 0.,
        superior: lo > 0.5,
        equivalent: lo > -0.5 && hi < 0.5,
    }
}

pub fn run() {
    let selections = [[0, 0], [0, 1], [1, 1]];
    compare_support(
        "complete",
        [[1, 3], [3, 1]],
        selections,
        Support {
            point: Some(50.),
            missing: 0,
            interval: Some([26.25, 73.75]),
        },
        Some([26.25, 73.75]),
    );
    compare_support(
        "partial",
        [[0, 0], [1, 3]],
        selections,
        Support {
            point: Some(25.),
            missing: 1,
            interval: None,
        },
        Some([25., 25.]),
    );
    compare_support(
        "all draws undefined with supported point",
        [[0, 0], [1, 3]],
        [[0, 0]; 3],
        Support {
            point: Some(25.),
            missing: 3,
            interval: None,
        },
        None,
    );
    compare_support(
        "zero support",
        [[0, 0], [0, 0]],
        selections,
        Support {
            point: None,
            missing: 3,
            interval: None,
        },
        None,
    );

    for (bounds, legacy, [positive, superior, equivalent]) in [
        ([0.10, 0.30], "small", [true, false, true]),
        ([0.10, 0.50], "unresolved", [true, false, false]),
        ([0.50, 0.70], "unresolved", [true, false, false]),
        ([0.51, 0.70], "positive", [true, true, false]),
        ([0., 0.30], "small", [false, false, true]),
        ([-0.50, -0.10], "unresolved", [false, false, false]),
    ] {
        check(
            &format!("legacy {bounds:?}"),
            legacy,
            inherited::classify(bounds),
            "margin 0.5",
        );
        check(
            &format!("separate {bounds:?}"),
            Flags {
                positive,
                superior,
                equivalent,
            },
            flags(bounds),
            "same interval and margin",
        );
    }
    let bounds = [0.10, 0.30];
    let reference = Flags {
        positive: true,
        superior: false,
        equivalent: true,
    };
    let base = flags(bounds);
    for (name, wrong) in [
        (
            "omit direction",
            Flags {
                positive: false,
                ..base
            },
        ),
        (
            "omit equivalence",
            Flags {
                equivalent: false,
                ..base
            },
        ),
        (
            "infer superiority",
            Flags {
                superior: true,
                ..base
            },
        ),
    ] {
        check(
            &format!("reject {name} {wrong:?}"),
            false,
            wrong == reference,
            "unchanged [0.10,0.30], margin 0.5 and other two flags",
        );
    }
}
