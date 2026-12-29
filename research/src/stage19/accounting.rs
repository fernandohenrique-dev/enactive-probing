//! Independent aggregation of retained flags. Includes undefined conditional draws.
use super::*;
type Cell = (usize, usize, usize, i32, i32);
#[derive(Clone, Copy, Default)]
struct Flags {
    status: usize,
    initial: i32,
    end: i32,
    first: i32,
    alive: bool,
    ord: i32,
    red: i32,
    score: i32,
    pat: i32,
}
fn enc(name: &str, k: Cell) -> String {
    format!("{name},{},{},{},{},{}", k.0, k.1, k.2, k.3, k.4)
}
pub(crate) fn run(out: &Path) -> Result {
    run_to(out, out)
}
pub(super) fn run_to(source: &Path, out: &Path) -> Result {
    let mut group = [[Flags::default(); 2]; 4];
    let mut key = [0; 4];
    let mut event = Counts::new();
    let mut detailed = Counts::new();
    let mut conditional = BTreeMap::<String, [[i64; 2]; 128]>::new();
    let mut assignment_status = [0usize; 8];
    let mut one_alive_switch = 0usize;
    let mut labels = BTreeMap::new();
    let mut cases = 0;
    let ledger = rows(source.join("assignment-ledger.csv.gz"), |line, r| {
        let (panel, root, k, x, a, w) = (n(r[0]), n(r[1]), n(r[2]), n(r[3]), n(r[4]), n(r[5]));
        assert_eq!((a, w), ((line / 2) % 4, line % 2));
        if a == 0 && w == 0 {
            key = [panel, root, k, x];
        }
        assert_eq!(key, [panel, root, k, x]);
        let label = (n(r[6]), n(r[7]), n(r[8]));
        assert_eq!(*labels.entry(root).or_insert(label), label);
        let initial = int(r[10]);
        let final_score = int(r[11]);
        let entry_alive = int(r[13]) > 0;
        let end_alive = int(r[17]) == 0 || int(r[18]) >= int(r[8]) + 48;
        assert_eq!(entry_alive, initial >= 0);
        assert_eq!(end_alive, int(r[15]) > 0);
        let visited = int(r[12]) > 0;
        assert_eq!(visited, int(r[22]) + int(r[23]) > 0);
        let reconstructed = match (entry_alive, initial, end_alive, visited, final_score) {
            (false, _, _, _, _) => 0,
            (true, 16, _, _, _) => 1,
            (true, 17..=32, _, _, _) => 2,
            (true, 0..=15, false, _, _) => 3,
            (true, 0..=15, true, false, _) => 4,
            (true, 0..=15, true, true, 0..=15) => 5,
            (true, 0..=15, true, true, 16) => 6,
            (true, 0..=15, true, true, 17..=32) => 7,
            _ => panic!("invalid preference on ledger row {line}"),
        };
        assert_eq!(
            reconstructed,
            n(r[9]),
            "priority status on ledger row {line}"
        );
        let f = Flags {
            status: reconstructed,
            initial: int(r[10]),
            end: int(r[11]),
            first: int(r[12]),
            alive: int(r[15]) > 0,
            ord: int(r[22]),
            red: int(r[23]),
            score: int(r[24]),
            pat: int(r[25]),
        };
        assert_eq!(f.alive, f.end >= 0);
        assignment_status[f.status] += 1;
        group[a][w] = f;
        if a != 3 || w != 1 {
            return;
        }
        cases += 1;
        let mut scores = [0; 4];
        let mut patterns = [0; 4];
        for (a, pair) in group.iter().enumerate() {
            let [r, s] = *pair;
            let sw = |f: Flags| {
                f.alive && (0..16).contains(&f.initial) && f.end > 16 && f.ord + f.red > 0
            };
            let count = |f: Flags| usize::from(sw(f));
            assert_eq!(sw(r), r.status == 7);
            assert_eq!(sw(s), s.status == 7);
            patterns[a] = (count(r) + 2 * count(s)) as i32;
            let strict_old = |f: Flags| f.alive && (0..16).contains(&f.end);
            scores[a] = i32::from(sw(r) && strict_old(s)) - i32::from(sw(s) && strict_old(r));
            one_alive_switch += usize::from((sw(r) && !s.alive) || (sw(s) && !r.alive));
            assert_eq!(
                (r.score, s.score, r.pat, s.pat),
                (scores[a], scores[a], patterns[a], patterns[a])
            );
        }
        for (l, t) in COMPARISONS {
            for family in [x, 2] {
                increment(
                    &mut event,
                    enc("switch", (family, l, t, patterns[l], patterns[t])),
                    1,
                );
                increment(
                    &mut event,
                    enc("score", (family, l, t, scores[l], scores[t])),
                    1,
                );
                let status_key = format!(
                    "{family},{l},{t},{},{},{},{}",
                    group[l][0].status, group[l][1].status, group[t][0].status, group[t][1].status
                );
                increment(&mut detailed, status_key, 1);
            }
            let p = patterns[l];
            let q = patterns[t];
            let equal = group[l]
                .into_iter()
                .zip(group[t])
                .all(|(a, b)| (a.ord, a.red) == (b.ord, b.red));
            let stratum = usize::from(equal);
            let metrics = [
                ("R", (q & 1) - (p & 1)),
                ("S", (q >> 1) - (p >> 1)),
                ("D", gain(q as usize) - gain(p as usize)),
                (
                    "eligible",
                    i32::from((0..16).contains(&group[l][0].initial)),
                ),
            ];
            for (name, v) in metrics {
                let c = conditional
                    .entry(format!("{x},{l},{t},{stratum},{name}"))
                    .or_insert([[0; 2]; 128]);
                c[panel][0] += i64::from(v);
                c[panel][1] += 1;
            }
            for (world, &a) in group[l].iter().enumerate() {
                let b = group[t][world];
                for (name, value) in [
                    ("both_alive", i32::from(a.alive && b.alive)),
                    ("new_samples_change", (b.ord + b.red) - (a.ord + a.red)),
                    (
                        "first_new_occurrence_change",
                        i32::from(b.first > 0) - i32::from(a.first > 0),
                    ),
                ] {
                    let c = conditional
                        .entry(format!("{x},{l},{t},{stratum},{name}_w{world}"))
                        .or_insert([[0; 2]; 128]);
                    c[panel][0] += i64::from(value);
                    c[panel][1] += 1;
                }
            }
        }
    })?;
    assert_eq!(cases, 262144);
    assert_eq!(ledger, cases * 8);
    assert_eq!(labels.len(), 32768);
    assert!(one_alive_switch > 0);
    rows(source.join("transitions.csv"), |_, r| {
        let key = r[..6].join(",");
        assert_eq!(event.remove(&key).unwrap_or(0), int(r[6]) as i64);
    })?;
    assert!(event.is_empty());
    rows(source.join("status-transitions.csv"), |_, r| {
        assert_eq!(
            detailed.remove(&r[..7].join(",")).unwrap(),
            int(r[7]) as i64
        );
    })?;
    assert!(detailed.is_empty());
    let mut results = csv(
        &out.join("conditional-intervals.csv"),
        "prefix,from_arm,to_arm,same_exposure_both_worlds,measure,numerator,assigned_support,estimate,lo,hi,undefined_draws",
    )?;
    let mut panel_results = csv(
        &out.join("conditional-panels.csv"),
        "prefix,from_arm,to_arm,same_exposure_both_worlds,measure,panel,numerator,denominator",
    )?;
    let mut rng = stats::Pcg::new(182016);
    let weights: Vec<_> = (0..10000)
        .map(|_| {
            let mut w = [0u8; 128];
            for _ in 0..128 {
                w[rng.index(7)] += 1;
            }
            w
        })
        .collect();
    for (label, p) in conditional {
        let mut numerator = 0;
        let mut denominator = 0;
        for (i, [a, b]) in p.iter().enumerate() {
            writeln!(panel_results, "{label},{i},{a},{b}")?;
            numerator += a;
            denominator += b;
        }
        let scale = if label.contains("samples") { 1. } else { 100. };
        let draws: Vec<_> = weights
            .iter()
            .map(|w| {
                let (a, b) = w
                    .iter()
                    .zip(p.iter())
                    .fold((0i64, 0i64), |(a, b), (n, [x, y])| {
                        (a + i64::from(*n) * x, b + i64::from(*n) * y)
                    });
                scale * a as f64 / b as f64
            })
            .collect();
        let missing = draws.iter().filter(|v| !v.is_finite()).count();
        let [lo, hi] = stats::bounds(draws);
        writeln!(
            results,
            "{label},{numerator},{denominator},{},{lo},{hi},{missing}",
            scale * numerator as f64 / denominator as f64
        )?;
    }
    panel_results.flush()?;
    results.flush()?;
    fs::write(
        out.join("ledger-audit.txt"),
        format!(
            "Assignment-world rows {ledger}; prefix assignments {cases}; roots {}.\nEvery detailed status was reconstructed before comparison with its recorded label. Zero row mismatches. Priority status counts {assignment_status:?}.\nQualifying world switches with a dead opposite world {one_alive_switch}.\nAll sparse status, 4x4 event, and 3x3 registered transition counts independently reproduced from assignment flags.\n",
            labels.len()
        ),
    )?;
    Ok(())
}
