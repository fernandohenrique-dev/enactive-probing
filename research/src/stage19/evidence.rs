//! Fold recorded observations. The trace auditor never advances a simulated world.
use super::*;
#[derive(Clone, Copy)]
struct Event {
    t: usize,
    before: i32,
    after: i32,
    proposal: usize,
    executed: usize,
    pulse: usize,
    payout: i32,
    ties: usize,
    stay: bool,
}
#[derive(Default, Clone)]
struct Fold {
    counts: [usize; 16],
    tuples: Vec<u8>,
}
impl Fold {
    fn append(&mut self, e: Event) {
        let mut best = e.ties;
        for xor in [1, 2, 3] {
            let candidate = e.ties ^ xor;
            if crate::trace::value(&self.counts, candidate)
                > crate::trace::value(&self.counts, best)
            {
                best = candidate;
            }
        }
        assert_eq!(best, e.proposal);
        if e.pulse == 2 {
            assert_eq!((e.after, e.payout), (0, 0));
            return;
        }
        assert!(e.pulse < 2 && e.payout.abs() == 12);
        let first = e.executed * 4 + 2 * e.pulse;
        assert_eq!(e.stay, self.counts[first + 1] > self.counts[first]);
        let key = first + usize::from(e.payout > 0);
        self.counts[key] += 1;
        self.tuples.push(key as u8);
    }
}
const ARMS: [&str; 10] = [
    "original",
    "cross",
    "same_replica",
    "cross_replica",
    "input",
    "table",
    "floor_original",
    "floor_cross",
    "early",
    "delayed",
];
pub(super) fn check(src: &Path, i: usize, data: &Panel, counts: &mut [u64; 7]) -> Result {
    let mut streams: BTreeMap<(usize, usize, i32, i32), Vec<Event>> = BTreeMap::new();
    let mut roots = HashSet::new();
    rows(src.join(format!("data/{i:03}-trace.csv.gz")), |_, r| {
        let root = n(r[0]);
        roots.insert(root);
        let (x, a) = match r[2] {
            "A" => (-1, -2),
            "prefixA" => (0, -1),
            "prefixH" => (1, -1),
            name => {
                let (x, s) = name.split_once('-').unwrap();
                (int(x), ARMS.iter().position(|v| *v == s).unwrap() as i32)
            }
        };
        streams
            .entry((root, n(r[1]), x, a))
            .or_default()
            .push(Event {
                t: n(r[3]),
                before: int(r[5]),
                after: int(r[6]),
                proposal: 2 * n(r[7]) + n(r[8]),
                executed: 2 * n(r[9]) + n(r[10]),
                pulse: n(r[11]),
                payout: int(r[12]),
                stay: n(r[13]) == 1,
                ties: 2 * n(r[15]) + n(r[16]),
            });
        counts[0] += 1;
    })?;
    let expected: HashSet<_> = (0..2)
        .map(|d| {
            (640000 + i * 256..640000 + (i + 1) * 256)
                .find(|&r| data[index(i, r, 0, 0, 0)].old == d)
                .unwrap()
        })
        .collect();
    assert_eq!(roots, expected);
    for root in roots {
        let mut acquired = Fold::default();
        let acq = streams.remove(&(root, 8, -1, -2)).unwrap();
        assert_eq!(acq.len(), 512);
        for (j, e) in acq.into_iter().enumerate() {
            assert_eq!(e.t, j + 1);
            acquired.append(e);
        }
        for k in 0..4 {
            for x in 0..2 {
                let base = data[index(i, root, k, x, 0)];
                let b = base.boundary;
                let mut prefix = acquired.clone();
                let events = streams.remove(&(root, k, x as i32, -1)).unwrap_or_default();
                assert_eq!(events.len(), (b - 1).min(base.bouts as usize));
                for (j, e) in events.into_iter().enumerate() {
                    assert_eq!(e.t, j + 1);
                    prefix.append(e);
                }
                for world in [k, k + 4] {
                    let mut snapshots: BTreeMap<(usize, usize), Fold> = BTreeMap::new();
                    for a in 0..10 {
                        let mut fold = prefix.clone();
                        let mut energy = base.start;
                        let records = streams
                            .remove(&(root, world, x as i32, a as i32))
                            .unwrap_or_default();
                        if a < 4 {
                            let life = data[index(i, root, world, x, a)];
                            assert_eq!(records.len(), (life.bouts as usize + 1).saturating_sub(b));
                        }
                        if base.start > 0 && a < 4 {
                            snapshots.insert((a, 0), fold.clone());
                        }
                        for (j, e) in records.into_iter().enumerate() {
                            assert_eq!(e.t, b + j);
                            if j > 0 || !matches!(a, 6 | 7) {
                                assert_eq!(e.before, energy);
                            }
                            fold.append(e);
                            energy = e.after;
                            if a < 4
                                && energy > 0
                                && let Some(cp) = [b, b + 12, b + 48, b + 256, 4097]
                                    .iter()
                                    .position(|t| *t == e.t + 1)
                            {
                                snapshots.insert((a, cp), fold.clone());
                            }
                        }
                    }
                    for (l, r) in COMPARISONS {
                        for cp in 0..5 {
                            counts[1] += 1;
                            let lv = data[index(i, root, world, x, l)].prefer[cp];
                            let rv = data[index(i, root, world, x, r)].prefer[cp];
                            if lv < 0 || rv < 0 {
                                counts[5] += 1;
                                continue;
                            }
                            let (Some(a), Some(b)) =
                                (snapshots.get(&(l, cp)), snapshots.get(&(r, cp)))
                            else {
                                counts[6] += 1;
                                continue;
                            };
                            if a.tuples == b.tuples {
                                assert_eq!(a.counts, b.counts);
                                counts[2] += 1;
                            }
                            if a.counts == b.counts {
                                assert_eq!(lv, rv);
                                counts[3] += 1
                            } else {
                                counts[4] += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(streams.is_empty());
    assert_eq!(counts[6], 0);
    Ok(())
}
