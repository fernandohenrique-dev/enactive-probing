//! Stage 16. Timing sees comparative returns only. The controlled copies below
//! are run after both main lives and have no route back into learning.
pub mod maintenance;
use super::*;

const SHUFFLE: u64 = 0x1601_0000_0000_0000;
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Actual,
    Shuffled,
    Fee,
    Neutral,
}

// Each slot holds the signed physical delta in the low five bits (biased
// by 18), the redirect bit and the realized settlement in units of 12.
fn pack(delta: i32, redirect: bool, pay: i16) -> f64 {
    debug_assert!((-18..=10).contains(&delta) && matches!(pay, -12 | 0 | 12));
    f64::from(delta + 18 + 32 * i32::from(redirect) + 64 * (1 + i32::from(pay) / 12))
}
fn unpack(value: f64) -> (i32, bool, i32) {
    let x = value as i32;
    ((x & 31) - 18, x & 32 != 0, (((x >> 6) & 3) - 1) * 12)
}
pub(in crate::probing::discovery::revisit::pulse::viability) fn push(
    h: &mut Errors,
    delta: i32,
    r: bool,
    pay: i16,
) {
    let slot = &mut h.recent[h.count % 12];
    let old = if h.count >= 12 { unpack(*slot).0 } else { 0 };
    h.sum += f64::from(delta - old);
    *slot = pack(delta, r, pay);
    h.count += 1;
}

fn permute(pay: &mut [i32; 12], root: u64, t: usize) {
    let mut rng = SplitMix64(SHUFFLE ^ (root << 12) ^ ((t - 1) as u64));
    for n in (2..=12u64).rev() {
        let min = n.wrapping_neg() % n;
        let mut draw = rng.next();
        while draw < min {
            draw = rng.next();
        }
        pay.swap(n as usize - 1, (draw % n) as usize);
    }
}

impl Kind {
    // The random key only constructs P's control. No timing row contains
    // the root, the clock, the mapping, or any future observation.
    pub(in crate::probing::discovery::revisit::pulse::viability) fn read(
        self,
        h: &Errors,
        p: i32,
        root: u64,
        t: usize,
    ) -> (usize, usize) {
        if self == Self::Neutral {
            return (1, 6);
        }
        if h.count < 12 {
            return (1, 0);
        }
        if h.sum > -12. {
            return (1, 1);
        }
        let mut pay = [0; 12];
        let (mut n, mut x, mut total) = (0, 0, 0);
        for (i, y) in pay.iter_mut().enumerate() {
            let (_, r, v) = unpack(h.recent[(h.count + i) % 12]);
            *y = v;
            if r {
                n += 1;
                x += v;
            }
            total += v;
        }
        if self == Self::Fee {
            return if h.sum + f64::from(n * p) > -12. {
                (0, 4)
            } else {
                (2, 5)
            };
        }
        if n == 0 || n == 12 {
            return (1, 2);
        }
        if self == Self::Shuffled {
            permute(&mut pay, root, t);
            x = pay[..n as usize].iter().sum();
        }
        match ((x - p * n) * (12 - n)).cmp(&((total - x) * n)) {
            std::cmp::Ordering::Less => (0, 4),
            std::cmp::Ordering::Greater => (2, 5),
            std::cmp::Ordering::Equal => (1, 3),
        }
    }
}

#[derive(PartialEq, Debug)]
struct Step {
    a: (usize, usize),
    obs: Option<(usize, i16, bool)>,
    energy: i32,
}
struct CopyRun {
    life: Life,
    steps: Vec<Step>,
    h: Mind,
    tokens: usize,
}
fn replay(w: &World, k: usize, x: &Snapshot, mask: u16, waive: bool) -> CopyRun {
    let mut h = x.h.clone();
    let mut life = Life {
        energy: x.energy,
        ..Default::default()
    };
    let mut tokens = x.tokens;
    let mut steps = Vec::with_capacity(12);
    for i in 0..12 {
        let t = x.t + i;
        let draw = w.draws[t - 1];
        let proposal = h.evidence.choose(draw.scene.ties);
        let redirect = mask & (1 << i) != 0;
        let a = if redirect {
            assert!(tokens > 0);
            tokens -= 1;
            let m = 1 - proposal.0;
            (m, draw.cmd[m])
        } else {
            proposal
        };
        let before = life.energy;
        life.bouts += 1;
        life.debit(2 + if redirect && !waive { price(k) } else { 0 });
        let obs = if life.death == 0 {
            let (obs, _) = h.observe(draw.scene, w.convention(k, t), a, false);
            let pay = if obs.2 { obs.1 } else { 0 };
            life.settle(i32::from(pay));
            push(&mut h.errors, life.energy - before, redirect, pay);
            Some(obs)
        } else {
            None
        };
        steps.push(Step {
            a,
            obs,
            energy: life.energy,
        });
        if life.death != 0 {
            break;
        }
    }
    assert_eq!(
        life.energy,
        x.energy - life.debited + life.pay + life.loss - life.spill
    );
    CopyRun {
        life,
        steps,
        h,
        tokens,
    }
}

fn equal_minds(a: &Mind, b: &Mind) {
    assert_eq!(a.evidence.counts, b.evidence.counts);
    assert_eq!(a.copy.counts, b.copy.counts);
    assert_eq!((a.visits, a.last), (b.visits, b.last));
    assert_eq!(a.errors.recent, b.errors.recent);
    assert_eq!(
        (a.errors.sum, a.errors.count),
        (b.errors.sum, b.errors.count)
    );
}

fn check_factual(run: &CopyRun, log: &Audit) {
    let end = log.snapshots[0].as_ref().unwrap();
    assert_eq!(run.life.death, 0);
    assert_eq!((run.life.energy, run.tokens), (end.energy, end.tokens));
    equal_minds(&run.h, &end.h);
    for (s, e) in run.steps.iter().zip(&log.windows[0]) {
        assert_eq!(s.a, e.a);
        assert_eq!(s.obs, Some((e.feedback.pulse, e.feedback.payout, e.stay)));
    }
}

// One assigned prefix per direction of schedule donation. A missing schedule
// remains missing. No dead donor is padded with invented follow decisions.
fn compare(w: &World, k: usize, logs: &[Audit; 2], out: &mut Writer) -> io::Result<()> {
    assert_eq!(logs[0].prefix.is_some(), logs[1].prefix.is_some());
    if let [Some(a), Some(b)] = logs.each_ref().map(|l| l.prefix.as_ref()) {
        equal_minds(&a.h, &b.h);
        assert_eq!(
            (a.energy, a.tokens, a.s, a.proposal),
            (b.energy, b.tokens, b.s, b.proposal)
        );
    }
    for (donor, log) in logs.iter().enumerate() {
        write!(out, "{},{k},{donor}", w.b.root)?;
        let Some(x) = &log.prefix else {
            writeln!(out, ",1,0,0,-1{}", ",-1".repeat(48))?;
            continue;
        };
        if log.snapshots[0].is_none() {
            writeln!(out, ",2,{},{},-1{}", x.energy, x.tokens, ",-1".repeat(48))?;
            continue;
        }
        let mask = log.windows[0]
            .iter()
            .enumerate()
            .fold(0u16, |acc, (i, e)| acc | (u16::from(e.redirect) << i));
        write!(out, ",0,{},{},{mask}", x.energy, x.tokens)?;
        for branch in 0..2 {
            let context = k + branch * 4;
            let paid = replay(w, context, x, mask, false);
            let ordinary = replay(w, context, x, 0, false);
            let waived = replay(w, context, x, mask, true);
            if donor == branch {
                check_factual(&paid, log);
            }
            if mask == 0 {
                assert_eq!(paid.steps, ordinary.steps);
            }
            if price(k) == 0 {
                assert_eq!(paid.steps, waived.steps);
            }
            for (a, b) in paid.steps.iter().zip(&waived.steps) {
                assert_eq!(a.a, b.a);
                if a.obs.is_some() {
                    assert_eq!(a.obs, b.obs);
                }
                assert!(a.energy <= b.energy);
            }
            for run in [&paid, &ordinary, &waived] {
                let l = &run.life;
                write!(
                    out,
                    ",{},{},{},{},{},{},{},{}",
                    l.energy, l.bouts, l.death, l.debited, l.pay, l.spill, l.loss, run.tokens
                )?;
            }
        }
        writeln!(out)?;
    }
    Ok(())
}

fn sensor(arm: &str) -> Sensor {
    match arm {
        "A" | "A64" => Sensor::Pairing(Kind::Actual),
        "P" | "P64" | "Api" => Sensor::Pairing(Kind::Shuffled),
        "A0" => Sensor::Pairing(Kind::Neutral),
        "C" | "C64" => Sensor::Pairing(Kind::Fee),
        "T" | "T64" => Sensor::Trajectory,
        "N" | "N64" => Sensor::Adjusted,
        _ => unreachable!(),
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
    shuffle(&mut train, &mut SplitMix64(1700000 + i as u64));
    let mut tables = [Input::Full; 5].map(Table::new);
    let labels = ["A", "P", "C", "T", "N"];
    for (name, q) in labels.into_iter().zip(&tables) {
        table_rows(&mut files.tables, i, name, 0, q, &[0; STATES])?;
    }
    let mut halfway = tables.clone();
    for (j, cell) in train.into_iter().enumerate() {
        let b = block(400000 + (256 * i + j) as u64, cell / 8);
        let w = World::new(b, false, &mut files.trace)?;
        let k = cell % 8;
        for (name, q) in labels.into_iter().zip(&mut tables) {
            let l = simulate(
                &w,
                k,
                name,
                Mode::Train(q),
                sensor(name),
                None,
                None,
                &mut files.trace,
            )?;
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
    shuffle(&mut cells, &mut SplitMix64(1800000 + i as u64));
    let mut seen = [0; 2];
    let mut copies = Writer::new(File::create(dir.join(format!("{i:03}-copies.csv")))?);
    write!(copies, "root,context,donor,reason,energy,tokens,mask")?;
    for scenario in ["R1", "R0", "RW", "S1", "S0", "SW"] {
        for key in [
            "end", "bouts", "death", "debit", "pay", "spill", "loss", "tokens",
        ] {
            write!(copies, ",{scenario}_{key}")?;
        }
    }
    writeln!(copies)?;
    let mut reasons = Writer::new(File::create(dir.join(format!("{i:03}-reasons.csv")))?);
    writeln!(
        reasons,
        "root,context,arm,warm,other,unmixed,tie,low,high,neutral"
    )?;
    let mut occ = [[0; STATES]; 5];
    let mut mid = [[0; STATES]; 5];
    let mut extra = [[0; STATES]; 2];
    for (j, cell) in cells.into_iter().enumerate() {
        let b = block(440000 + (256 * i + j) as u64, cell);
        let sample = seen[b.old_marker] == 0;
        seen[b.old_marker] += 1;
        let w = World::new(b, sample, &mut files.trace)?;
        let pre = assay(&w, &w.pre, w.convention(0, 0));
        files.score(b.root, 8, "pre", 0, pre)?;
        for settings in 0..4 {
            let mut logs = [0, 1].map(|_| Audit {
                paired: true,
                ..Default::default()
            });
            for (branch, audit) in logs.iter_mut().enumerate() {
                let k = settings + branch * 4;
                let mut record = |name: &str, l: &Life, files: &mut Files| -> io::Result<()> {
                    if l.reasons[0] > 0 || l.reasons[6] > 0 {
                        assert_eq!(l.bouts, l.reasons.iter().sum());
                        write!(reasons, "{},{k},{name}", b.root)?;
                        for n in l.reasons {
                            write!(reasons, ",{n}")?;
                        }
                        writeln!(reasons)?;
                    }
                    files.record(&w, k, name, l, pre, 0)
                };
                for (idx, name) in labels.into_iter().enumerate() {
                    let l = simulate(
                        &w,
                        k,
                        name,
                        Mode::Frozen(&tables[idx], &mut occ[idx]),
                        sensor(name),
                        if idx == 0 { Some(audit) } else { None },
                        None,
                        &mut files.trace,
                    )?;
                    if idx == 0 {
                        audit.finish(&w, k, &tables[0], &l, &mut files, &mut ledger)?;
                    }
                    record(name, &l, &mut files)?;
                    let label = ["A64", "P64", "C64", "T64", "N64"][idx];
                    let l = simulate(
                        &w,
                        k,
                        label,
                        Mode::Frozen(&halfway[idx], &mut mid[idx]),
                        sensor(label),
                        None,
                        None,
                        &mut files.trace,
                    )?;
                    record(label, &l, &mut files)?;
                }
                for (idx, name) in ["Api", "A0"].into_iter().enumerate() {
                    let l = simulate(
                        &w,
                        k,
                        name,
                        Mode::Frozen(&tables[0], &mut extra[idx]),
                        sensor(name),
                        None,
                        None,
                        &mut files.trace,
                    )?;
                    record(name, &l, &mut files)?;
                }
                for (name, mode) in [
                    ("G", Mode::Greedy),
                    ("R", Mode::Reference),
                    ("S", Mode::Spatial),
                ] {
                    let l = play(&w, k, name, mode, &mut files.trace)?;
                    record(name, &l, &mut files)?;
                }
            }
            compare(&w, settings, &logs, &mut copies)?;
        }
    }
    for (j, name) in labels.into_iter().enumerate() {
        table_rows(&mut files.tables, i, name, 64, &halfway[j], &mid[j])?;
        table_rows(&mut files.tables, i, name, 256, &tables[j], &occ[j])?;
    }
    // Aπ and AØ use A's table. Only their evaluation occupancy differs.
    for (idx, name) in ["Api", "A0"].into_iter().enumerate() {
        table_rows(&mut files.tables, i, name, 256, &tables[0], &extra[idx])?;
    }
    copies.flush()?;
    ledger.flush()?;
    reasons.flush()?;
    files.flush()
}

pub fn run(dir: &Path) -> io::Result<()> {
    workers(dir, panel)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn capacities_and_namespaces() {
        assert_eq!(STATES, 144);
        assert_eq!(Table::new(Input::Full).q.len() * 2, 288);
        assert_eq!(Errors::default().recent.len(), 16);
        for delta in -18..=10 {
            for r in [true, false] {
                for y in [-12, 0, 12] {
                    assert_eq!(unpack(pack(delta, r, y)), (delta, r, i32::from(y)));
                }
            }
        }
        let mut tags = std::collections::HashSet::new();
        for tag in [
            SHUFFLE,
            SWITCH,
            COMMAND,
            TRAIN,
            0x67bf_1b27_a1ce_0362,
            0x7842_c6ba_e250_0931,
            0xfb92_2e28_60fc_49a3,
        ] {
            assert!(tags.insert(tag >> 32));
        }
        let mut roots = std::collections::HashSet::new();
        for range in [
            0u64..372768,
            400000..432768,
            440000..472768,
            1500000..1500128,
            1600000..1600128,
            1700000..1700128,
            1800000..1800128,
        ] {
            for r in range {
                assert!(roots.insert(r));
            }
        }
    }
    #[test]
    fn proposed_examples_and_missing_actions() {
        for (success, code) in [(vec![3], 0), (vec![0], 1), (vec![3, 4], 0), (vec![0, 1], 2)] {
            let mut h = Errors::default();
            for i in 0..12 {
                assert_eq!(Kind::Actual.read(&h, 4, 980001, i + 1), (1, 0));
                let y = if success.contains(&i) { 12 } else { 0 };
                push(&mut h, y - 2 - 4 * i32::from(i < 3), i < 3, y as i16);
            }
            assert_eq!(Kind::Actual.read(&h, 4, 980001, 13).0, code);
            assert_eq!(h.sum, if success.len() == 1 { -24. } else { -12. });
            assert_eq!(
                Kind::Fee.read(&h, 4, 980001, 13).0,
                if success.len() == 1 { 2 } else { 0 }
            );
            for _ in 0..12 {
                push(&mut h, -2, false, 0);
            }
            assert_eq!(Kind::Actual.read(&h, 4, 980001, 25), (1, 2));
            assert_eq!(h.sum, -24.);
            for _ in 0..12 {
                push(&mut h, 0, true, 12);
            }
            assert_eq!(Kind::Actual.read(&h, 4, 980001, 37), (1, 1));
        }
    }

    #[test]
    fn paired_shuffle_and_exhaustive_subset_weights() {
        // Six permutations of three distinct indices give equal subset weights.
        let mut seen = [0; 3];
        for a in 0..3 {
            for b in 0..2 {
                let mut arr = [0, 1, 2];
                arr.swap(2, a);
                arr.swap(1, b);
                seen[arr[0]] += 1;
            }
        }
        assert_eq!(seen, [2; 3]);
        let original = std::array::from_fn(|i| i as i32);
        let mut counts = [0i32; 12];
        for i in 0..12000 {
            let mut p = original;
            permute(&mut p, 980000 + i, 27);
            counts[p[0] as usize] += 1;
            let mut repeat = original;
            permute(&mut repeat, 980000 + i, 27);
            assert_eq!(repeat, p);
            p.sort();
            assert_eq!(p, original);
        }
        assert!(counts.iter().all(|v| (v - 1000).abs() < 150));
    }

    #[test]
    fn off_sample_bridge_and_factored_copies() {
        let mut sink = io::sink();
        let mut w = World::new(block(980500, 2), false, &mut sink).unwrap();
        w.boundary = 1;
        let mut q = Table::new(Input::Full);
        for s in 0..STATES {
            q.q[s][s % 2] = 1.;
        }
        for name in ["T", "N"] {
            let a = play(&w, 2, name, Mode::Frozen(&q, &mut [0; STATES]), &mut sink).unwrap();
            let b = simulate(
                &w,
                2,
                name,
                Mode::Frozen(&q, &mut [0; STATES]),
                sensor(name),
                None,
                None,
                &mut sink,
            )
            .unwrap();
            assert_eq!(
                (a.slots, a.area, a.checkpoints),
                (b.slots, b.area, b.checkpoints)
            );
        }
        for k in [2, 3] {
            let mut audits = [0, 1].map(|_| Audit {
                paired: true,
                ..Default::default()
            });
            for (branch, audit) in audits.iter_mut().enumerate() {
                let l = simulate(
                    &w,
                    k + 4 * branch,
                    "A",
                    Mode::Frozen(&q, &mut [0; STATES]),
                    sensor("A"),
                    Some(audit),
                    None,
                    &mut sink,
                )
                .unwrap();
                let again = simulate(
                    &w,
                    k + 4 * branch,
                    "A",
                    Mode::Frozen(&q, &mut [0; STATES]),
                    sensor("A"),
                    None,
                    None,
                    &mut sink,
                )
                .unwrap();
                assert_eq!(
                    (l.slots, l.area, l.checkpoints),
                    (again.slots, again.area, again.checkpoints)
                );
                let x = audit.prefix.as_ref().unwrap();
                assert_eq!(x.h.errors.count, 0);
                let mask = audit.windows[0]
                    .iter()
                    .enumerate()
                    .fold(0, |v, (i, e)| v | (u16::from(e.redirect) << i));
                check_factual(&replay(&w, k + 4 * branch, x, mask, false), audit);
                let ordinary = replay(&w, k + 4 * branch, x, 0, false);
                let free = replay(&w, k + 4 * branch, x, 0, true);
                assert_eq!(free.steps, ordinary.steps);
                let paid = replay(&w, k + 4 * branch, x, mask, false);
                let waived = replay(&w, k + 4 * branch, x, mask, true);
                if k == 2 {
                    assert_eq!(paid.steps, waived.steps);
                }
                for (p, f) in paid.steps.iter().zip(waived.steps) {
                    assert_eq!((p.a, p.obs), (f.a, f.obs));
                }
            }
            equal_minds(
                &audits[0].prefix.as_ref().unwrap().h,
                &audits[1].prefix.as_ref().unwrap().h,
            );
        }
    }
}
