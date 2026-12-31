//! Eight static synthetic cells. The tiny tables and counts are made up for this audit.
//! No engine, simulated lives, empirical outcomes or prospective assignments.
use crate::{MIXED, check, pilot};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Identity(&'static str, usize, usize);
#[derive(Clone, Copy, Debug, PartialEq)]
struct Cell {
    tag: Identity,
    // Two synthetic rows, both recommending the same action in every table.
    body: [[i8; 2]; 2],
    exposure: bool,
    // Named counts are [reversal, sham] in each permission, out of 20.
    ee: [i128; 2],
    eu: [i128; 2],
    contribution: i128,
}
type Cells = [[Cell; 4]; 2];
const TABLES: [[[i8; 2]; 2]; 4] = [
    [[0, 1], [1, 2]],
    [[0, 2], [1, 3]],
    [[0, 3], [1, 4]],
    [[0, 4], [1, 5]],
];
// Executed physical markers, oldest first. The tested site is 1.
// It occurs eight times cumulatively, last exactly twelve observations ago.
const MARKERS: [u8; 19] = [1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const A: Identity = Identity("A", 0, 0);
const H: Identity = Identity("H", 1, 1);
const AP: Identity = Identity("Ap", 2, 0);
const HP: Identity = Identity("Hp", 3, 1);

fn baseline() -> Cells {
    let make = |tag: Identity, r| {
        let ee = [8, 5];
        let eu = [r, 6];
        Cell {
            tag,
            body: TABLES[tag.1],
            exposure: tag.2 == 0,
            ee,
            eu,
            contribution: (eu[0] - eu[1]) - (ee[0] - ee[1]),
        }
    };
    [
        [make(A, 7), make(H, 16), make(AP, 12), make(HP, 8)],
        [make(H, 14), make(A, 1), make(HP, 7), make(AP, 11)],
    ]
}

fn recommendations(data: Cells) -> [[bool; 4]; 2] {
    data.map(|row| {
        row.map(|cell| {
            let [follow, redirect] = cell.body[usize::from(cell.exposure)];
            redirect > follow
        })
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Order {
    Named,
    ReversePermission,
    ReverseWorld,
}

fn calculate(cell: Cell, order: Order) -> (i128, i128, i128) {
    let score = |[r, s]: [i128; 2]| {
        if order == Order::ReverseWorld {
            s - r
        } else {
            r - s
        }
    };
    let (ee, eu) = (score(cell.ee), score(cell.eu));
    (
        ee,
        eu,
        if order == Order::ReversePermission {
            ee - eu
        } else {
            eu - ee
        },
    )
}

// The verifier is indexed by builder and arm, never by the reported table.
// It reconstructs both subtraction steps and joins the contribution to its key.
fn inspect(data: Cells, order: Order) -> Vec<(usize, usize, &'static str)> {
    let mut errors = Vec::new();
    for (builder, row) in data.iter().enumerate() {
        for (arm, c) in row.iter().enumerate() {
            let reader = builder ^ (arm % 2);
            let table = reader + 2 * (arm / 2);
            let label = ["A", "H", "Ap", "Hp"][table];
            let exposure = if reader == 0 {
                MARKERS.iter().filter(|&&m| m == 1).count() >= 8
            } else {
                MARKERS.iter().rev().take(11).any(|&m| m == 1)
            };
            let (ee, eu, delta) = calculate(*c, order);
            let problem = if c.tag.1 > 3 || c.tag.2 > 1 {
                "index"
            } else if (c.tag.0, c.tag.1) != (label, table) {
                "mapping"
            } else if c.tag.2 != reader {
                "reader"
            } else if c.body != TABLES[table] {
                "table bytes"
            } else if c.exposure != exposure {
                "exposure"
            } else if ee != c.ee[0] - c.ee[1] || eu != c.eu[0] - c.eu[1] {
                "R-S"
            } else if delta != eu - ee {
                "EU-EE"
            } else if c.contribution != delta || delta != MIXED[builder].0[arm] {
                "keyed contribution"
            } else {
                continue;
            };
            errors.push((builder, arm, problem));
        }
    }
    errors
}
fn exercise(label: &str, data: Cells, order: Order, expected: &[(usize, usize, &str)]) {
    let clean = baseline();
    let effects = data.map(|row| pilot::evaluate(row.map(|c| c.contribution)));
    assert!(effects.iter().all(|&y| pilot::reconciles(y)));
    assert_eq!(recommendations(data), recommendations(clean));
    for (i, row) in data.iter().enumerate() {
        for (j, c) in row.iter().enumerate() {
            assert_eq!((c.ee, c.eu), (clean[i][j].ee, clean[i][j].eu));
        }
        if order != Order::Named {
            assert_eq!(effects[i], MIXED[i].1.map(|v| -v));
        }
    }
    check(
        &format!(
            "{label} effects={effects:?} first changed cell={:?}",
            data.iter()
                .flatten()
                .zip(clean.iter().flatten())
                .find(|(a, b)| a != b)
                .map(|(a, _)| a)
        ),
        expected.to_vec(),
        inspect(data, order),
        "physical history, raw counts, actions and identities preserved",
    );
}
pub fn run() {
    let clean = baseline();
    assert_eq!(
        clean.map(|r| r.map(|c| c.contribution)),
        MIXED.map(|(d, _)| d)
    );
    exercise("named cells", clean, Order::Named, &[]);
    for (order, reason) in [
        (Order::ReversePermission, "EU-EE"),
        (Order::ReverseWorld, "R-S"),
    ] {
        let changed = clean.map(|row| {
            row.map(|c| Cell {
                contribution: calculate(c, order).2,
                ..c
            })
        });
        let wrong: Vec<_> = (0..8).map(|i| (i / 4, i % 4, reason)).collect();
        exercise(&format!("{order:?}"), changed, order, &wrong);
    }
    let mut swapped = clean;
    for row in &mut swapped {
        let [_, _, a, h] = row;
        std::mem::swap(&mut a.tag, &mut h.tag);
    }
    exercise(
        "primed tuples",
        swapped,
        Order::Named,
        &[
            (0, 2, "mapping"),
            (0, 3, "mapping"),
            (1, 2, "mapping"),
            (1, 3, "mapping"),
        ],
    );
    let mut numbers = clean;
    let [_, _, a, h] = &mut numbers[0];
    std::mem::swap(&mut a.contribution, &mut h.contribution);
    exercise(
        "exchange values under correct labels",
        numbers,
        Order::Named,
        &[(0, 2, "keyed contribution"), (0, 3, "keyed contribution")],
    );
    let mut altered = clean;
    altered[0][2].body = TABLES[3];
    exercise(
        "other bytes",
        altered,
        Order::Named,
        &[(0, 2, "table bytes")],
    );
    let mut altered = clean;
    altered[0][2].tag.2 = 1;
    exercise("A-prime recent", altered, Order::Named, &[(0, 2, "reader")]);
    let mut altered = clean;
    altered[0][2].tag.2 = 2;
    exercise("reader index 2", altered, Order::Named, &[(0, 2, "index")]);
    let mut altered = clean;
    altered[0][2].tag.1 = 4;
    exercise("table index 4", altered, Order::Named, &[(0, 2, "index")]);
    let mut altered = clean;
    altered[1][2].exposure = MARKERS[7..].contains(&1);
    exercise(
        "H-prime window 12",
        altered,
        Order::Named,
        &[(1, 2, "exposure")],
    );
}
