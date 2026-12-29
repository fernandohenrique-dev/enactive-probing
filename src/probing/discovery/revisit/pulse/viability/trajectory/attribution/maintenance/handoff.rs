//! Stage 18. Frozen timing tables share the Stage 17 learner and physical world.
use super::*;
pub mod replay;
pub mod temporal;

const NAMES: [&str; 10] = [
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
#[derive(Clone)]
struct State {
    mind: Mind,
    energy: i32,
    tokens: usize,
    bouts: usize,
    death: usize,
}
impl State {
    fn initial(w: &World, k: usize) -> Self {
        let mut mind = w.pre.clone();
        mind.errors = Errors::default();
        Self {
            mind,
            energy: reserve(k),
            tokens: 64,
            bouts: 0,
            death: 0,
        }
    }
    fn step(&mut self, w: &World, k: usize, p: Action, redirect: usize) -> (Action, Obs) {
        self.bouts += 1;
        let t = self.bouts;
        let d = w.draws[t - 1];
        let alt = p.0 ^ 1;
        let a = if redirect == 1 {
            self.tokens -= 1;
            (alt, d.cmd[alt])
        } else {
            p
        };
        let mut l = Life {
            energy: self.energy,
            ..Default::default()
        };
        l.debit(2 + redirect as i32 * price(k));
        let obs = if l.energy > 0 {
            let (obs, _) = self.mind.observe(d.scene, w.convention(k, t), a, false);
            let pay = if obs.2 { obs.1 } else { 0 };
            l.settle(i32::from(pay));
            push(
                &mut self.mind.errors,
                l.energy - self.energy,
                redirect != 0,
                pay,
            );
            let hist = &mut self.mind.errors;
            hist.recent[(hist.count - 1) % 12] += (RECENT * a.0) as f64;
            Some(obs)
        } else {
            None
        };
        self.energy = l.energy;
        self.death = l.death;
        (a, obs)
    }
}
type Models18 = [Table; 4];
#[derive(Copy, Clone)]
struct Reader {
    table: usize,
    history: usize,
}
fn reader(x: usize, arm: usize, offset: usize) -> Reader {
    let y = x ^ 1;
    let (table, history) = match arm {
        0 | 6 => (x, x),
        1 | 7 => (y, y),
        2 => (x + 2, x),
        3 => (y + 2, y),
        4 => (x, y),
        5 => (y, x),
        8 if offset < 12 => (y, y),
        9 if (12..24).contains(&offset) => (y, y),
        8 | 9 => (x, x),
        _ => unreachable!(),
    };
    Reader { table, history }
}
struct Lookup {
    row: usize,
    bit: usize,
    raw: i8,
    action: usize,
    n: [u32; 2],
    gap: f64,
}
fn lookup(s: &State, p: Action, fee: i32, r: Reader, q: &Models18, base: Option<&Mind>) -> Lookup {
    let h = &s.mind;
    let alt = p.0 ^ 1;
    let value = match (r.history, base) {
        (0, Some(b)) => h.visits[alt] - b.visits[alt],
        (1, Some(b)) => {
            8 * usize::from(
                (0..11.min(h.errors.count - b.errors.count))
                    .any(|i| recent(&h.errors, i) / RECENT == alt),
            )
        }
        (0, None) => exposure(View::Lifetime, h, alt),
        _ => exposure(View::Physical, h, alt),
    };
    let code = Kind::Actual.read(&h.errors, fee, 0, 0).0;
    let row = Sensor::index(code, s.energy, fee, value, s.tokens);
    let tab = &q[r.table];
    let gap = tab.q[row][1] - tab.q[row][0];
    Lookup {
        row,
        bit: usize::from(value >= 8),
        raw: if gap == 0. {
            0
        } else if gap > 0. {
            1
        } else {
            -1
        },
        action: tab.action(row),
        n: tab.n[row],
        gap,
    }
}
fn schedule(panel: usize, key: u64, cells: usize) -> Vec<usize> {
    let mut v: Vec<_> = (0..256).map(|j| j % cells).collect();
    shuffle(&mut v, &mut SplitMix64(key + panel as u64));
    v
}
fn train18(panel: usize, out: &mut Writer, tables: &mut Writer) -> io::Result<Models18> {
    let mut q = std::array::from_fn(|_| Table::new(Input::Full));
    for replica in 0..2 {
        let base = [600000, 680000][replica];
        let key = [2100000, 2300000][replica];
        for (j, cell) in schedule(panel, key, 32).into_iter().enumerate() {
            let w = World::new(
                block(base + (panel * 256 + j) as u64, cell / 8),
                false,
                &mut io::sink(),
            )?;
            let k = cell % 8;
            for x in 0..2 {
                let arm = ["A", "H"][x];
                let mut rec = Recorder::new(arm, false, true, k);
                let life = simulate_logged(
                    &w,
                    k,
                    arm,
                    Mode::Train(&mut q[2 * replica + x]),
                    PAIR,
                    None,
                    None,
                    &mut io::sink(),
                    Some(&mut rec),
                )?;
                writeln!(
                    out,
                    "{},{cell},{replica},{x},{},{}",
                    w.b.root, life.bouts, life.death
                )?;
            }
        }
    }
    for (i, table) in q.iter().enumerate() {
        table_rows(
            tables,
            panel,
            ["A", "H", "Ap", "Hp"][i],
            256,
            table,
            &[0; STATES],
        )?;
    }
    Ok(q)
}
struct Logs {
    lives: Writer,
    assays: Writer,
    trace: Writer,
    first: Writer,
    behavior: Writer,
    late: Writer,
}
fn readings(out: &mut Writer, ls: &[Lookup]) -> io::Result<()> {
    for l in ls {
        write!(
            out,
            ",{},{},{},{},{},{},{}",
            l.row, l.bit, l.raw, l.action, l.n[0], l.n[1], l.gap
        )?;
    }
    writeln!(out)
}
fn prefix(w: &World, k: usize, x: usize, q: &Models18, out: &mut Logs) -> io::Result<State> {
    let mut s = State::initial(w, k);
    for t in 1..=w.boundary {
        if s.energy == 0 {
            break;
        }
        let p = s.mind.evidence.choose(w.draws[t - 1].scene.ties);
        let ls = [0, 1, 2, 3].map(|arm| lookup(&s, p, price(k), reader(x, arm, 0), q, None));
        write!(
            out.behavior,
            "{},{k},{x},{t},{},{}",
            w.b.root, w.boundary, s.tokens
        )?;
        readings(&mut out.behavior, &ls)?;
        if t == w.boundary {
            break;
        }
        let before = s.energy;
        let (a, obs) = s.step(w, k, p, ls[0].action);
        if w.sample {
            write_trace(
                &mut out.trace,
                w.b.root,
                k,
                ["prefixA", "prefixH"][x],
                t,
                w.draws[t - 1].scene,
                ls[0].row,
                p,
                a,
                obs,
                before,
                s.energy,
            )?;
        }
    }
    Ok(s)
}
#[allow(clippy::too_many_arguments)]
fn continuation18(
    w: &World,
    k: usize,
    x: usize,
    arm: usize,
    start: &State,
    q: &Models18,
    out: &mut Logs,
    diagnostics: bool,
) -> io::Result<()> {
    let mut s = start.clone();
    let b = w.boundary;
    let end = if arm < 4 { H } else { b + 47 };
    let checkpoints = [b, b + 12, b + 48, b + 256, H + 1];
    let mut seen = [false; 6];
    let mut first_visit = 0;
    let mut redirects = 0;
    let mut correct = 0;
    let mut feedback = 0;
    let mut charged = 0;
    let mut window_bouts = 0;
    let mut window_cost = 0;
    let mut window_redirects = 0;
    for t in b..=end + 1 {
        if checkpoints.contains(&t) {
            let score = if s.energy > 0 { choice(w, &s.mind) } else { -1 };
            writeln!(
                out.assays,
                "{},{k},{x},{arm},{t},{score},{first_visit},{},{redirects},{feedback},{correct},{charged}",
                w.b.root, s.energy
            )?;
        }
        if t > end {
            break;
        }
        if s.energy == 0 {
            continue;
        }
        let p = s.mind.evidence.choose(w.draws[t - 1].scene.ties);
        let decision = lookup(&s, p, price(k), reader(x, arm, t - b), q, None);
        if arm == 0 && diagnostics && t < b + 48 {
            for (other, seen_before) in seen.iter_mut().enumerate().skip(1) {
                let opponent = reader(x, other, t - b);
                let original = reader(x, 0, t - b);
                let second = lookup(&s, p, price(k), opponent, q, None);
                let expired = s.mind.errors.count - start.mind.errors.count >= 11;
                let first = decision.action != second.action && !*seen_before;
                if first || expired {
                    let lhs = lookup(&s, p, price(k), original, q, Some(&start.mind));
                    let rhs = lookup(&s, p, price(k), opponent, q, Some(&start.mind));
                    if expired {
                        if original.history == 1 {
                            assert_eq!(lhs.bit, decision.bit)
                        }
                        if opponent.history == 1 {
                            assert_eq!(rhs.bit, second.bit)
                        }
                    }
                    if first {
                        *seen_before = true;
                        write!(
                            out.first,
                            "{},{k},{x},{other},{t},{},{},{},{}",
                            w.b.root,
                            s.tokens,
                            p.0,
                            s.energy,
                            usize::from(expired)
                        )?;
                        readings(
                            &mut out.first,
                            &[lookup(&s, p, price(k), original, q, None), lhs, second, rhs],
                        )?;
                    }
                    if expired {
                        let row = |r| lookup(&s, p, price(k), r, q, Some(&start.mind)).action;
                        writeln!(
                            out.late,
                            "{},{k},{x},{other},{t},{},{},{},{}",
                            w.b.root,
                            decision.action,
                            lookup(&s, p, price(k), opponent, q, None).action,
                            row(original),
                            row(opponent)
                        )?;
                    }
                }
            }
        }
        let before = s.energy;
        let (a, obs) = s.step(w, k, p, decision.action);
        redirects += decision.action;
        charged += before.min(2 + price(k) * decision.action as i32);
        if (arm == 8 && t - b < 12) || (arm == 9 && (12..24).contains(&(t - b))) {
            window_bouts += 1;
            window_cost += before.min(2 + price(k) * decision.action as i32);
            window_redirects += decision.action;
        }
        if let Some((_, pay, stay)) = obs {
            feedback += 1;
            correct += usize::from((pay > 0) == stay);
            if a.0 == w.b.new_marker() && first_visit == 0 {
                first_visit = t;
            }
        }
        if w.sample {
            write_trace(
                &mut out.trace,
                w.b.root,
                k,
                &format!("{x}-{}", NAMES[arm]),
                t,
                w.draws[t - 1].scene,
                decision.row,
                p,
                a,
                obs,
                before,
                s.energy,
            )?;
        }
    }
    writeln!(
        out.lives,
        "{},{},{},{b},{k},{x},{arm},{},{},{},{},{},{window_bouts},{window_cost},{window_redirects}",
        w.b.root,
        w.b.old_marker,
        w.b.polarity,
        start.energy,
        start.tokens,
        s.bouts,
        s.energy,
        s.death
    )
}

impl Logs {
    fn open(dir: &Path, i: usize) -> io::Result<Self> {
        let head = |prefix: &str, names: &[&str]| {
            let mut s = prefix.to_string();
            for name in names {
                for field in ["row", "bit", "raw", "action", "n0", "n1", "gap"] {
                    s.push_str(&format!(",{name}_{field}"));
                }
            }
            s
        };
        Ok(Self {
            lives: writer(
                dir,
                i,
                "lives",
                "root,old,polarity,boundary,context,prefix,arm,starting_energy,starting_tokens,bouts,end_energy,death,window_bouts,window_cost,window_redirects",
            )?,
            assays: writer(
                dir,
                i,
                "assays",
                "root,context,prefix,arm,t,new,first_feedback,energy,redirects,feedback,correct,charged",
            )?,
            first: writer(
                dir,
                i,
                "first",
                &head(
                    "root,context,prefix,comparison,t,tokens,proposal,energy,expired",
                    &[
                        "original",
                        "restricted_original",
                        "other",
                        "restricted_other",
                    ],
                ),
            )?,
            behavior: writer(
                dir,
                i,
                "behavior",
                &head(
                    "root,context,prefix,t,boundary,tokens",
                    &["original", "cross", "same_replica", "cross_replica"],
                ),
            )?,
            late: writer(
                dir,
                i,
                "late",
                "root,context,prefix,comparison,t,original,other,restricted_original,restricted_other",
            )?,
            trace: writer(
                dir,
                i,
                "trace",
                "root,context,arm,t,state,before,after,proposed,proposed_command,marker,command,pulse,payout,stay,left,tie0,tie1,food0,shadow0,flip0,food1,shadow1,flip1",
            )?,
        })
    }
    fn flush(&mut self) -> io::Result<()> {
        for f in [
            &mut self.lives,
            &mut self.assays,
            &mut self.first,
            &mut self.behavior,
            &mut self.late,
            &mut self.trace,
        ] {
            f.flush()?
        }
        Ok(())
    }
}
fn panel18(dir: &Path, i: usize) -> io::Result<()> {
    let mut out = Logs::open(dir, i)?;
    let mut training = writer(dir, i, "training", "root,cell,replica,family,bouts,death")?;
    let mut tables = writer(
        dir,
        i,
        "tables",
        "panel,family,epoch,state,q0,q1,n0,n1,occupancy",
    )?;
    let q = train18(i, &mut training, &mut tables)?;
    training.flush()?;
    tables.flush()?;
    let mut sample = [false; 2];
    for (j, c) in schedule(i, 2200000, 4).into_iter().enumerate() {
        let b = block(640000 + (i * 256 + j) as u64, c);
        let w = World::new(b, !sample[b.old_marker], &mut out.trace)?;
        sample[b.old_marker] = true;
        for k in 0..4 {
            let prefixes = [
                prefix(&w, k, 0, &q, &mut out)?,
                prefix(&w, k, 1, &q, &mut out)?,
            ];
            for (x, s) in prefixes.iter().enumerate() {
                let other = &prefixes[1 - x];
                let mut floor = s.clone();
                if s.energy > 0 && other.energy > 0 {
                    floor.energy = s.energy.min(other.energy);
                    floor.tokens = s.tokens.min(other.tokens);
                }
                for arm in 0..10 {
                    for context in [k, k + 4] {
                        continuation18(
                            &w,
                            context,
                            x,
                            arm,
                            if matches!(arm, 6 | 7) { &floor } else { s },
                            &q,
                            &mut out,
                            true,
                        )?;
                    }
                }
            }
        }
    }
    out.flush()
}
pub fn run(dir: &Path) -> io::Result<()> {
    workers(dir, panel18)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allocation() {
        let mut ids = std::collections::HashSet::new();
        for panel in 0..128 {
            for (base, key, cells) in [
                (600000, 2100000, 32),
                (640000, 2200000, 4),
                (680000, 2300000, 32),
            ] {
                let mut counts = vec![0; cells];
                assert!(ids.insert(key + panel as u64));
                for (j, c) in schedule(panel, key, cells).into_iter().enumerate() {
                    assert!(ids.insert(base + (panel * 256 + j) as u64));
                    counts[c] += 1;
                }
                assert!(counts.iter().all(|n| *n == 256 / cells));
            }
        }
    }
    #[test]
    fn replay_and_observation_expiry() {
        let mut q = std::array::from_fn(|_| Table::new(Input::Full));
        for (j, tab) in q.iter_mut().enumerate() {
            for s in 0..STATES {
                tab.q[s][1] = if (s + j) % 3 == 1 { 2. } else { 0. };
            }
        }
        for boundary in [1, 16, 256] {
            let mut w = World::new(block(934012, 3), false, &mut io::sink()).unwrap();
            w.boundary = boundary;
            for x in 0..2 {
                for k in [0, 4, 3, 7] {
                    let name = ["A", "H"][x];
                    let mut log = Recorder::new(name, true, false, k);
                    let reference = simulate_logged(
                        &w,
                        k,
                        name,
                        Mode::Frozen(&q[x], &mut [0; STATES]),
                        PAIR,
                        None,
                        None,
                        &mut io::sink(),
                        Some(&mut log),
                    )
                    .unwrap();
                    let mut s = State::initial(&w, k);
                    let mut base = s.mind.clone();
                    for t in 1..=H {
                        if s.energy == 0 {
                            break;
                        }
                        let p = s.mind.evidence.choose(w.draws[t - 1].scene.ties);
                        if t == boundary {
                            base = s.mind.clone();
                            let snap = log.prefix.x.as_ref().unwrap();
                            equal_minds(&base, &snap.h);
                            assert_eq!((s.energy, s.tokens), (snap.energy, snap.tokens));
                        }
                        let l = lookup(&s, p, price(k), reader(x, 0, 0), &q, None);
                        if t >= boundary {
                            for arm in [0, 1, 2, 3, 4, 5] {
                                let r = reader(x, arm, 0);
                                let restricted = lookup(&s, p, price(k), r, &q, Some(&base));
                                if t == boundary {
                                    assert_eq!(restricted.bit, 0)
                                }
                                if t >= boundary + 11 && r.history == 1 {
                                    assert_eq!(
                                        restricted.bit,
                                        lookup(&s, p, price(k), r, &q, None).bit
                                    );
                                }
                            }
                        }
                        let (a, obs) = s.step(&w, k, p, l.action);
                        if let Some(e) = log.prefix.events.get(t - 1) {
                            assert_eq!(e.a, a);
                            assert_eq!(e.obs, obs);
                            assert_eq!(s.energy, e.energy);
                        }
                    }
                    assert_eq!(
                        (s.bouts, s.death, s.energy),
                        (reference.bouts, reference.death, reference.energy)
                    );
                }
            }
        }
    }
}
#[cfg(test)]
#[test]
fn identical_clones_and_read_only_diagnostics() {
    let temp = std::env::temp_dir().join(format!("handoff-fixture-{}", std::process::id()));
    fs::create_dir(&temp).unwrap();
    let mut w = World::new(block(935021, 1), true, &mut io::sink()).unwrap();
    w.boundary = 1;
    let mut q = std::array::from_fn(|_| Table::new(Input::Full));
    for (j, tab) in q.iter_mut().enumerate() {
        for i in 0..STATES {
            tab.q[i][1] = f64::from(((i / 9 + j) % 2) as u8);
        }
    }
    let mut s = State::initial(&w, 2);
    let saved = s.mind.clone();
    for index in 0..2 {
        let mut out = Logs::open(&temp, index).unwrap();
        let copied = s.clone();
        for arm in 0..10 {
            for k in [2, 6] {
                continuation18(&w, k, 0, arm, &copied, &q, &mut out, index == 1).unwrap();
            }
        }
        out.flush().unwrap();
    }
    for file in ["lives", "assays", "trace"] {
        assert_eq!(
            fs::read(temp.join(format!("000-{file}.csv"))).unwrap(),
            fs::read(temp.join(format!("001-{file}.csv"))).unwrap()
        );
    }
    equal_minds(&s.mind, &saved);
    s.energy = 2;
    let a = s.mind.evidence.choose(w.draws[0].scene.ties);
    assert!(s.step(&w, 2, a, 0).1.is_none());
    assert_eq!((s.death, s.bouts), (1, 1));
    let r = reader(0, 1, 0);
    assert_eq!((r.table, r.history), (1, 1));
    let r = reader(1, 0, 0);
    assert_eq!((r.table, r.history), (1, 1));
    for values in [[0., 1., -1., 2.], [1., 0., 2., -1.]] {
        let [aa, ab, ba, bb] = values;
        assert_eq!((ab - aa) + (bb - ab), (ba - aa) + (bb - ba));
    }
    fs::remove_dir_all(temp).unwrap();
}
