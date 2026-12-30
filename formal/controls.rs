//! EP-01 synthetic cells only. No engine, lives, bootstrap or Stage 22 fixtures.
pub const TARGETS: &[&str] = &["EP01.reconcile"];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Lookup(&'static str, usize, usize); // archive label, table index, history reader

// Independent derivation from builder and relative arm. Action equality is irrelevant.
fn bad_cells(observed: &[[Lookup; 4]; 2]) -> Vec<(usize, usize)> {
    let mut bad = Vec::new();
    for (builder, cells) in observed.iter().enumerate() {
        for (arm, &actual) in cells.iter().enumerate() {
            let reader = builder ^ (arm % 2);
            let table = reader + 2 * (arm / 2);
            if actual != Lookup(["A", "H", "Ap", "Hp"][table], table, reader) {
                bad.push((builder, arm));
            }
        }
    }
    bad
}

// Synthetic bounded signed contributions. This binary is compiled with overflow checks.
fn coordinates([d0, d1, d2, d3]: [i128; 4]) -> [i128; 5] {
    [d1 - d0, d2 - d0, d3 - d2, d1 - d3, d3 - d0]
}
fn balances([i, g, f, l, k]: [i128; 5]) -> bool {
    i == g + f + l && k == g + f && i - k == l
}

pub fn run() {
    let a = Lookup("A", 0, 0);
    let h = Lookup("H", 1, 1);
    let ap = Lookup("Ap", 2, 0);
    let hp = Lookup("Hp", 3, 1);
    let correct = [[a, h, ap, hp], [h, a, hp, ap]];
    let d = [-2, 3, 0, 1];
    let expected = [5, 2, 1, 2, 3];
    assert!(bad_cells(&correct).is_empty());
    assert_eq!(coordinates(d), expected);
    assert!(balances(expected));
    println!("PASS EP-01 eight synthetic lookups and signed arithmetic");

    let mut mislabeled = correct;
    for row in &mut mislabeled {
        row.swap(2, 3);
    }
    assert!(balances(coordinates(d))); // same numeric record, both labels exchanged
    assert_eq!(bad_cells(&mislabeled), [(0, 2), (0, 3), (1, 2), (1, 3)]);
    let mut permuted = d;
    permuted.swap(2, 3);
    assert!(balances(coordinates(permuted)));
    assert_eq!(coordinates(permuted)[2], -expected[2]);
    println!("PASS rejected primed swaps in four cells despite reconciled effects");

    let mut wrong_reader = correct;
    wrong_reader[0][2].2 = 1;
    assert_eq!(bad_cells(&wrong_reader), [(0, 2)]);
    println!("PASS rejected incorrect cumulative reader with correct table");

    let mut wrong_l = expected;
    assert_ne!(wrong_l[3], 0);
    wrong_l[3] = -wrong_l[3];
    assert!(!balances(wrong_l));
    assert_eq!(wrong_l[4], wrong_l[1] + wrong_l[2]);
    println!("PASS rejected reversed L with K intact");
}
