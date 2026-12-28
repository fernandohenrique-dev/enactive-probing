//! Stage 15. Replace the history coordinate, keeping one table and one ring.
pub mod attribution;
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Sensor {
    Legacy,
    Error,
    Trajectory,
    Adjusted,
    Pairing(attribution::Kind),
}
impl Sensor {
    pub(super) fn advance(self, h: &mut Errors, error: f64, delta: i32, fee: i32, omit: bool) {
        let x = match self {
            Self::Pairing(_) => unreachable!(),
            Self::Legacy => {
                if !omit {
                    h.push(error)
                }
                return;
            }
            Self::Error => error,
            Self::Trajectory => f64::from(delta),
            Self::Adjusted => f64::from(delta + fee),
        };
        let slot = &mut h.recent[h.count % 12];
        h.sum += x - *slot;
        *slot = x;
        h.count += 1;
    }
    fn code(self, h: &Errors) -> usize {
        if h.count < 12 {
            return 1;
        }
        match self {
            Self::Error => usize::from(h.sum / 12. >= 0.10) + usize::from(h.sum / 12. >= 0.20),
            Self::Trajectory | Self::Adjusted => {
                usize::from(h.sum > -12.) + usize::from(h.sum >= 12.)
            }
            Self::Legacy | Self::Pairing(_) => unreachable!(),
        }
    }
    pub(super) fn row(self, h: &Errors, e: i32, p: i32, v: usize, t: usize) -> usize {
        Self::index(self.code(h), e, p, v, t)
    }
    pub(super) fn index(code: usize, e: i32, p: i32, v: usize, t: usize) -> usize {
        let energy = [32, 64, 128].partition_point(|&x| x < e);
        let external = (energy * 2 + usize::from(p > 0)) * 2 + usize::from(v >= 8);
        (external * 3 + code) * 3 + usize::from(t > 0) + usize::from(t > 16)
    }
}

fn play(w: &World, k: usize, arm: &str, mode: Mode, trace: &mut impl Write) -> io::Result<Life> {
    let sensor = match arm {
        "T" | "T64" => Sensor::Trajectory,
        "N" | "N64" => Sensor::Adjusted,
        "B" | "B64" => Sensor::Error,
        "L" | "L64" | "G" | "Y" | "R" | "S" => Sensor::Legacy,
        _ => unreachable!(),
    };
    simulate(w, k, arm, mode, sensor, None, None, trace)
}

#[derive(Debug, PartialEq)]
pub(super) struct FirstProbe {
    pub a: (usize, usize),
    pub obs: Option<(usize, i16, bool)>,
    pub tokens: usize,
    pub energy: i32,
    pub delta: f64,
}
#[derive(Clone)]
pub(super) struct Snapshot {
    pub(super) h: Mind,
    pub t: usize,
    pub energy: i32,
    pub tokens: usize,
    s: usize,
    proposal: (usize, usize),
}
// Evaluator only. Store counts from before feedback for independent reconstruction.
struct Entry {
    before: i32,
    a: (usize, usize),
    redirect: bool,
    feedback: Feedback,
    counts: [u32; 2],
    stay: bool,
    controlled: usize,
}
const OFFSETS: [usize; 2] = [12, 48];
const HEADER: &str = "root,context,offset,reason,energy,tokens,visits,proposed,command,state,d,F,X,M,post_F,post_X,post_M";
#[derive(Default)]
pub(super) struct Audit {
    paired: bool,
    prefix: Option<Snapshot>,
    snapshots: [Option<Snapshot>; 2],
    windows: [Vec<Entry>; 2],
}
impl Audit {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn capture(
        &mut self,
        w: &World,
        t: usize,
        h: &Mind,
        energy: i32,
        tokens: usize,
        s: usize,
        proposal: (usize, usize),
    ) {
        if self.paired && t == w.boundary {
            self.prefix = Some(Snapshot {
                h: h.clone(),
                t,
                energy,
                tokens,
                s,
                proposal,
            });
        }
        for (i, offset) in OFFSETS.into_iter().enumerate() {
            if t == w.boundary + offset {
                self.snapshots[i] = Some(Snapshot {
                    h: h.clone(),
                    t,
                    energy,
                    tokens,
                    s,
                    proposal,
                });
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn record(
        &mut self,
        w: &World,
        k: usize,
        t: usize,
        h: &Mind,
        before: i32,
        a: (usize, usize),
        redirect: bool,
    ) {
        for (i, offset) in OFFSETS.into_iter().enumerate() {
            let end = w.boundary + offset;
            if (end - 12..end).contains(&t) {
                let conv = w.convention(k, t);
                let feedback = w.draws[t - 1].scene.feedback(conv, a.0, a.1);
                let counts = h.evidence.counts[a.0][a.1][feedback.pulse];
                let stay = h.evidence.stay_value(a.0, a.1, feedback.pulse) > 0.;
                self.windows[i].push(Entry {
                    before,
                    a,
                    redirect,
                    counts,
                    stay,
                    feedback,
                    controlled: conv.informative,
                });
            }
        }
    }

    fn finish(
        &self,
        w: &World,
        k: usize,
        q: &Table,
        life: &Life,
        out: &mut Files,
        ledger: &mut Writer,
    ) -> io::Result<()> {
        let r = w.b.root;
        for (i, offset) in OFFSETS.into_iter().enumerate() {
            let t = w.boundary + offset;
            write!(out.forks, "{r},{k},{offset},")?;
            assert_eq!(self.snapshots[i].is_some(), life.bouts >= t);
            let Some(x) = &self.snapshots[i] else {
                writeln!(
                    out.forks,
                    "1,0,{},-1,-1,-1,-1,0,0,0,0,0,0,0",
                    64 - life.slots.len()
                )?;
                continue;
            };
            let (m, c) = x.proposal;
            let visits = x.h.visits[1 - m];
            let reason = if x.tokens == 0 {
                2
            } else if x.h.errors.count < 12 {
                3
            } else {
                0
            };
            write!(
                out.forks,
                "{reason},{},{},{visits},{m},{c},{},",
                x.energy, x.tokens, x.s
            )?;
            if reason != 0 && !self.paired {
                writeln!(out.forks, "0,0,0,0,0,0,0")?;
                continue;
            }
            let window = &self.windows[i];
            assert_eq!(window.len(), 12);
            let mut energy = window[0].before;
            assert_eq!(f64::from(x.energy - energy), x.h.errors.sum);
            for (j, e) in window.iter().enumerate() {
                assert_eq!(e.before, energy);
                let fee = if e.redirect { price(k) } else { 0 };
                let pay = if e.stay {
                    i32::from(e.feedback.payout)
                } else {
                    0
                };
                let raw = energy - 2 - fee + pay;
                energy = raw.min(256);
                let [bad, good] = e.counts;
                writeln!(
                    ledger,
                    "{r},{k},{offset},{},{},{energy},2,{fee},{pay},{},{},{},{},{},{},{bad},{good},{}",
                    t - 12 + j,
                    e.before,
                    raw - energy,
                    u8::from(e.redirect),
                    e.a.0,
                    e.a.1,
                    e.feedback.pulse,
                    e.feedback.payout,
                    e.controlled
                )?;
            }
            assert_eq!(energy, x.energy);
            if reason != 0 {
                writeln!(out.forks, "0,0,0,0,0,0,0")?;
                continue;
            }
            let [follow, redirect, omit] = if i == 0 {
                ["F12", "X12", "M12"]
            } else {
                ["F48", "X48", "M48"]
            };
            let mut fork = |label, kind| {
                simulate(
                    w,
                    k,
                    label,
                    Mode::Fork(q, &x.h, kind),
                    if self.paired {
                        Sensor::Pairing(attribution::Kind::Actual)
                    } else {
                        Sensor::Trajectory
                    },
                    None,
                    Some(x),
                    &mut out.trace,
                )
            };
            let f = fork(follow, "F")?;
            let a = fork(redirect, "X")?;
            let b = fork(omit, "M")?;
            assert_eq!(a.first_probe, b.first_probe);
            let d = q.action(x.s);
            assert_eq!(
                [f.first_decision, a.first_decision, b.first_decision],
                [d; 3]
            );
            assert_eq!(life.slots.binary_search(&t).is_ok(), d == 1);
            assert_eq!(
                if d == 1 { a.bouts } else { f.bouts },
                (life.bouts + 1 - t).min(256)
            );
            writeln!(
                out.forks,
                "{d},{},{},{},{},{},{}",
                f.bouts, a.bouts, b.bouts, f.after_first, a.after_first, b.after_first
            )?;
        }
        Ok(())
    }
}

fn panel(dir: &Path, i: usize) -> io::Result<()> {
    let mut files = Files::with_header(dir, i, HEADER)?;
    let mut ledger = Writer::new(File::create(dir.join(format!("{i:03}-ledger.csv")))?);
    writeln!(
        ledger,
        "root,context,offset,t,before,after,base,fee,pay,spill,redirect,marker,command,pulse,payout,bad,good,controlled"
    )?;
    let mut train: Vec<_> = (0..256).map(|x| x % 32).collect();
    shuffle(&mut train, &mut SplitMix64(1500000 + i as u64));
    let mut tables = [Input::Full; 4].map(Table::new);
    let labels = ["T", "B", "L", "N"];
    for (name, q) in labels.into_iter().zip(&tables) {
        table_rows(&mut files.tables, i, name, 0, q, &[0; STATES])?;
    }
    let mut halfway = tables.clone();
    for (j, cell) in train.into_iter().enumerate() {
        let b = block(300000 + (256 * i + j) as u64, cell / 8);
        let w = World::new(b, false, &mut files.trace)?;
        let k = cell % 8;
        for (name, q) in labels.into_iter().zip(&mut tables) {
            let l = play(&w, k, name, Mode::Train(q), &mut files.trace)?;
            writeln!(
                files.training,
                "{},{},{},{k},{},{name},{},{},{}",
                b.root,
                b.old_marker,
                b.polarity,
                w.boundary,
                l.bouts,
                l.death,
                l.slots.len()
            )?;
        }
        if j == 63 {
            halfway = tables.clone();
        }
    }
    let mut cells: Vec<_> = (0..256).map(|x| x % 4).collect();
    shuffle(&mut cells, &mut SplitMix64(1600000 + i as u64));
    let mut seen = [0; 2];
    let mut groups: [Vec<_>; 4] = Default::default();
    for (j, cell) in cells.into_iter().enumerate() {
        let b = block(340000 + (256 * i + j) as u64, cell);
        let sample = seen[b.old_marker] == 0;
        seen[b.old_marker] += 1;
        groups[cell].push((b, sample));
    }
    let mut occ = [[0; STATES]; 4];
    let mut mid_occ = [[0; STATES]; 4];
    for group in groups {
        for pair in group.chunks_exact(2) {
            let mut worlds = Vec::new();
            for &(b, sample) in pair {
                let w = World::new(b, sample, &mut files.trace)?;
                let pre = assay(&w, &w.pre, w.convention(0, 0));
                files.score(b.root, 8, "A", 0, pre)?;
                worlds.push((w, pre));
            }
            for k in 0..8 {
                let mut schedules = Vec::new();
                for (w, pre) in &worlds {
                    let mut audit = Audit::default();
                    let l = simulate(
                        w,
                        k,
                        "T",
                        Mode::Frozen(&tables[0], &mut occ[0]),
                        Sensor::Trajectory,
                        Some(&mut audit),
                        None,
                        &mut files.trace,
                    )?;
                    audit.finish(w, k, &tables[0], &l, &mut files, &mut ledger)?;
                    files.record(w, k, "T", &l, *pre, 0)?;
                    schedules.push(l.slots);
                }
                for (j, (w, pre)) in worlds.iter().enumerate() {
                    let donor = worlds[1 - j].0.b.root;
                    let other = &schedules[1 - j];
                    for (arm, mode) in [
                        ("Y", Mode::Yoked(other)),
                        ("G", Mode::Greedy),
                        ("R", Mode::Reference),
                        ("S", Mode::Spatial),
                    ] {
                        let l = play(w, k, arm, mode, &mut files.trace)?;
                        if arm == "Y" {
                            assert!(
                                l.slots
                                    .iter()
                                    .copied()
                                    .eq(other.iter().copied().take_while(|&t| t <= l.bouts))
                            );
                        }
                        files.record(w, k, arm, &l, *pre, if arm == "Y" { donor } else { 0 })?;
                    }
                    for idx in 0..4 {
                        if idx > 0 {
                            let name = labels[idx];
                            let l = play(
                                w,
                                k,
                                name,
                                Mode::Frozen(&tables[idx], &mut occ[idx]),
                                &mut files.trace,
                            )?;
                            files.record(w, k, name, &l, *pre, 0)?;
                        }
                        let name = ["T64", "B64", "L64", "N64"][idx];
                        let l = play(
                            w,
                            k,
                            name,
                            Mode::Frozen(&halfway[idx], &mut mid_occ[idx]),
                            &mut files.trace,
                        )?;
                        files.record(w, k, name, &l, *pre, 0)?;
                    }
                }
            }
        }
    }
    for j in 0..4 {
        table_rows(
            &mut files.tables,
            i,
            labels[j],
            64,
            &halfway[j],
            &mid_occ[j],
        )?;
        table_rows(&mut files.tables, i, labels[j], 256, &tables[j], &occ[j])?;
    }
    ledger.flush()?;
    files.flush()
}

/// Each worker owns complete controller panels. Output ordering is independent of thread count.
pub fn run(dir: &Path) -> io::Result<()> {
    workers(dir, panel)
}
fn workers(dir: &Path, panel: fn(&Path, usize) -> io::Result<()>) -> io::Result<()> {
    fs::create_dir(dir)?;
    std::thread::scope(|scope| {
        let mut jobs = Vec::new();
        for worker in 0..6 {
            jobs.push(scope.spawn(move || -> io::Result<()> {
                for i in (worker..128).step_by(6) {
                    panel(dir, i)?;
                    eprintln!("Completed controller {i}");
                }
                Ok(())
            }));
        }
        for job in jobs {
            job.join().unwrap()?;
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allocation_and_stream_namespaces() {
        let mut keys = std::collections::HashSet::new();
        for tag in [
            SWITCH,
            COMMAND,
            TRAIN,
            0x67bf_1b27_a1ce_0362,
            0x7842_c6ba_e250_0931,
            0xfb92_2e28_60fc_49a3,
        ] {
            assert!(keys.insert(tag >> 20));
        }
        for range in [
            0..272768,
            300000..332768,
            340000..372768,
            1500000..1500128,
            1600000..1600128,
        ] {
            for r in range {
                assert!(keys.insert(r));
            }
        }
    }
    #[test]
    fn paths_capacity_and_thresholds() {
        assert_eq!(STATES, 144);
        let mut rows = [false; STATES];
        for sensor in [Sensor::Trajectory, Sensor::Adjusted, Sensor::Error] {
            let mut h = Errors::default();
            for _ in 0..12 {
                assert_eq!(sensor.code(&h), 1);
                sensor.advance(&mut h, 1., -2, 0, false);
            }
            assert_eq!(h.recent.len(), 16);
            assert_eq!(sensor.code(&h), if sensor == Sensor::Error { 2 } else { 0 });
        }
        let mut h = Errors {
            count: 12,
            ..Default::default()
        };
        for (v, c) in [(0.09, 0), (0.10, 1), (0.199, 1), (0.20, 2)] {
            h.sum = v * 12.;
            assert_eq!(Sensor::Error.code(&h), c);
        }
        for (v, c) in [(-12., 0), (-11., 1), (11., 1), (12., 2)] {
            h.sum = v;
            assert_eq!(Sensor::Trajectory.code(&h), c);
            for e in [32, 64, 128, 192] {
                for p in [0, 4] {
                    for a in [7, 8] {
                        for t in [0, 8, 64] {
                            rows[Sensor::Trajectory.row(&h, e, p, a, t)] = true;
                        }
                    }
                }
            }
        }
        assert!(rows.into_iter().all(|r| r));
        for e in [64, 192] {
            for (code, blocks) in [[2, 1, 0, 1], [1, 1, 1, 1], [0, 1, 2, 1]]
                .into_iter()
                .enumerate()
            {
                let mut energy = e;
                let mut history = Errors::default();
                for n in blocks {
                    for i in 1..=6 {
                        let delta = if (i == 3 && n > 0) || (i == 5 && n == 2) {
                            10
                        } else {
                            -2
                        };
                        energy += delta;
                        Sensor::Trajectory.advance(&mut history, 0., delta, 0, false);
                    }
                }
                assert_eq!(energy, e);
                assert_eq!(Sensor::Trajectory.code(&history), code);
            }
        }
        let mut adjusted = Errors::default();
        for _ in 0..12 {
            Sensor::Adjusted.advance(&mut adjusted, 0., -1, 4, false);
        }
        assert_eq!(adjusted.sum, 36.);
    }

    #[test]
    fn legacy_bridge_and_real_history_forks() {
        let sink = &mut io::sink();
        for cell in 0..4 {
            let mut w = World::new(block(950001 + cell as u64, cell), false, sink).unwrap();
            let k = 2;
            let mut q = Table::new(Input::Full);
            for s in 0..STATES {
                q.q[s][s % 2] = 1.;
            }
            for arm in ["G", "L"] {
                let mode = |occ| {
                    if arm == "G" {
                        Mode::Greedy
                    } else {
                        Mode::Frozen(&q, occ)
                    }
                };
                let mut occupancy = [0; STATES];
                let a = super::super::play(&w, k, arm, mode(&mut occupancy), sink).unwrap();
                let b = play(&w, k, arm, mode(&mut [0; STATES]), sink).unwrap();
                assert_eq!(
                    (a.slots, a.energy, a.area, a.checkpoints),
                    (b.slots, b.energy, b.area, b.checkpoints)
                );
            }
            w.boundary = 1;
            q.q.fill([1., 0.]);
            let mut audit = Audit::default();
            let orig = w.pre.evidence.counts;
            let live = simulate(
                &w,
                k,
                "T",
                Mode::Frozen(&q, &mut [0; STATES]),
                Sensor::Trajectory,
                Some(&mut audit),
                None,
                sink,
            )
            .unwrap();
            let x = audit.snapshots[0].as_ref().unwrap();
            assert_eq!(x.h.errors.count, 12);
            assert_eq!(x.h.errors.sum, f64::from(x.energy - 192));
            assert_eq!(x.h.visits.iter().sum::<usize>(), 524);
            let prev = x.h.evidence.counts;
            let mut fork = |kind| {
                simulate(
                    &w,
                    k,
                    kind,
                    Mode::Fork(&q, &x.h, kind),
                    Sensor::Trajectory,
                    None,
                    Some(x),
                    sink,
                )
                .unwrap()
            };
            let f = fork("F");
            let a = fork("X");
            let m = fork("M");
            assert_eq!(a.first_probe, m.first_probe);
            assert_eq!(f.bouts, (live.bouts - 12).min(256));
            assert_eq!(prev, x.h.evidence.counts);
            assert_eq!(orig, w.pre.evidence.counts);
            let repeat = play(&w, k, "T", Mode::Frozen(&q, &mut [0; STATES]), sink).unwrap();
            assert_eq!(
                (live.area, live.slots, live.checkpoints),
                (repeat.area, repeat.slots, repeat.checkpoints)
            );
            assert_eq!(q.q, [[1., 0.]; STATES]);
            let mut fatal = Snapshot {
                energy: 2,
                h: x.h.clone(),
                ..*x
            };
            fatal.s = Sensor::Trajectory.row(&fatal.h.errors, 2, 4, 0, 64);
            let dead = simulate(
                &w,
                3,
                "X",
                Mode::Fork(&q, &fatal.h, "X"),
                Sensor::Trajectory,
                None,
                Some(&fatal),
                sink,
            )
            .unwrap();
            assert_eq!((dead.bouts, dead.death, dead.after_first), (1, 1, 0));
        }
    }

    #[test]
    fn exact_exchange_includes_fixed_points() {
        for mask in 0..8 {
            let actions = [0, 1, 2].map(|i| (mask >> i) & 1);
            let mut totals = [0; 3];
            for i in 0..3 {
                for j in 0..3 {
                    if i != j {
                        for (pos, donor) in [i, j, 3 - i - j].into_iter().enumerate() {
                            totals[pos] += actions[donor];
                        }
                    }
                }
            }
            assert_eq!(totals, [2 * actions.iter().sum::<i32>(); 3]);
        }
    }
}
