//! Stage 14. Timing values persist across training lives. Evidence never does.
pub mod trajectory;
use super::*;
use std::{
    fs::{self, File},
    io::{self, BufWriter, Write},
    path::Path,
};
use trajectory::{Audit, Sensor, attribution::maintenance::Recorder as Stage17Recorder};
type Writer = BufWriter<File>;
const STATES: usize = 144;
const SWITCH: u64 = 0x1401_0000_0000_0000;
const COMMAND: u64 = 0x1402_0000_0000_0000;
const TRAIN: u64 = 0x1403_0000_0000_0000;
const H: usize = 4096;

#[derive(Default, Clone)]
struct Mind {
    evidence: Learner,
    copy: Learner,
    errors: Errors,
    visits: [usize; 2],
    last: usize,
}
impl Mind {
    fn perceive(
        &mut self,
        scene: Scene,
        conv: Convention,
        (m, c): (usize, usize),
        omit: bool,
    ) -> (usize, i16, bool) {
        let (obs, error) = self.observe(scene, conv, (m, c), omit);
        if !omit {
            self.errors.push(error);
        }
        obs
    }

    // Return the pre-feedback error separately so each policy can reuse one buffer.
    fn observe(
        &mut self,
        scene: Scene,
        conv: Convention,
        (m, c): (usize, usize),
        omit: bool,
    ) -> ((usize, i16, bool), f64) {
        let pred = self.evidence.counts[m][c]
            .map(|[bad, good]| f64::from(good + 1) / f64::from(bad + good + 2));
        let f = scene.feedback(conv, m, c);
        let stay = self.evidence.stay_value(m, c, f.pulse) > 0.;
        assert_eq!(stay, self.copy.stay_value(m, c, f.pulse) > 0.);
        if !omit {
            self.evidence.observe(c, f);
            self.copy.observe(
                c,
                Feedback {
                    marker: m,
                    pulse: f.pulse,
                    payout: f.payout,
                },
            );
            assert_eq!(self.copy.counts, self.evidence.counts);
            self.visits[m] += 1;
        }
        self.last = m;
        (
            (f.pulse, f.payout, stay),
            (f64::from(u8::from(f.payout > 0)) - pred[f.pulse]).powi(2),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Input {
    Full,
    NoEnergy,
    NoPrice,
}
#[derive(Clone)]
struct Table {
    input: Input,
    q: [[f64; 2]; STATES],
    n: [[u32; 2]; STATES],
}
impl Table {
    fn new(input: Input) -> Self {
        Self {
            input,
            q: [[0.; 2]; STATES],
            n: [[0; 2]; STATES],
        }
    }
    fn update(&mut self, s: usize, a: usize, target: f64) {
        self.n[s][a] += 1;
        self.q[s][a] += f64::from(self.n[s][a]).powf(-0.6) * (target - self.q[s][a]);
    }
    fn action(&self, s: usize) -> usize {
        usize::from(!s.is_multiple_of(3) && self.q[s][1] > self.q[s][0])
    }
}
// Only this projection enters the controller. The last digit encodes feasibility.
fn state(
    input: Input,
    energy: i32,
    price: i32,
    error: f64,
    alternative: usize,
    tokens: usize,
) -> usize {
    let e = if input == Input::NoEnergy {
        0
    } else {
        [32, 64, 128].partition_point(|&x| x < energy)
    };
    let p = usize::from(input != Input::NoPrice && price > 0);
    let v = usize::from(alternative >= 8) + usize::from(alternative >= 32);
    let t = usize::from(tokens > 0) + usize::from(tokens > 16);
    (((e * 2 + p) * 2 + usize::from(error >= 0.20)) * 3 + v) * 3 + t
}
#[derive(Clone, Copy)]
struct Draw {
    scene: Scene,
    cmd: [usize; 2],
    random: Option<usize>,
    slot: Option<usize>,
}
struct World {
    b: Block,
    boundary: usize,
    pre: Mind,
    draws: Vec<Draw>,
    bank: [Scene; 32],
    sample: bool,
}
impl World {
    fn new(b: Block, sample: bool, trace: &mut impl Write) -> io::Result<Self> {
        let mut stream = Streams::new(b.root);
        let mut pre = Mind::default();
        for i in 1..=512 {
            let scene = stream.next().0;
            let a = pre.evidence.choose(scene.ties);
            let obs = pre.perceive(scene, b.convention(Phase::Acquisition), a, false);
            if sample {
                write_trace(trace, b.root, 8, "A", i, scene, 0, a, a, Some(obs), 0, 0)?;
            }
        }
        let mut commands = SplitMix64(b.root ^ COMMAND);
        let mut random = SplitMix64(b.root ^ TRAIN);
        let schedule = random_schedule(b);
        let sites = coverage::sites(b.root);
        let draws = (0..H)
            .map(|i| {
                let r = random.next();
                Draw {
                    scene: stream.next().0,
                    cmd: [bit(&mut commands), bit(&mut commands)],
                    random: (r < u64::MAX / 10).then_some(bit(&mut random)),
                    slot: (i % 64 + 1 == schedule[i / 64].0).then_some(sites[i / 64]),
                }
            })
            .collect();
        Ok(Self {
            b,
            boundary: 1 + (SplitMix64(b.root ^ SWITCH).next() % 256) as usize,
            pre,
            draws,
            bank: assay_scenes(b),
            sample,
        })
    }
    fn convention(&self, k: usize, t: usize) -> Convention {
        self.b.convention(if k < 4 && t >= self.boundary {
            Phase::Reversal
        } else {
            Phase::Sham
        })
    }
    fn protected(&self, k: usize, trace: &mut impl Write) -> io::Result<Mind> {
        let mut h = self.pre.clone();
        for t in 1..=32 {
            let scene = self.draws[t - 1].scene;
            let a = h.evidence.choose(scene.ties);
            let obs = h.perceive(scene, self.convention(k, t), a, false);
            if self.sample {
                write_trace(
                    trace,
                    self.b.root,
                    k,
                    "B",
                    t,
                    scene,
                    0,
                    a,
                    a,
                    Some(obs),
                    0,
                    0,
                )?;
            }
        }
        Ok(h)
    }
}

#[allow(clippy::too_many_arguments)]
fn write_trace(
    out: &mut impl Write,
    root: u64,
    k: usize,
    arm: &str,
    t: usize,
    scene: Scene,
    s: usize,
    proposal: (usize, usize),
    a: (usize, usize),
    obs: Option<(usize, i16, bool)>,
    before: i32,
    after: i32,
) -> io::Result<()> {
    let (pulse, pay, stay) = obs.unwrap_or((2, 0, false));
    write!(
        out,
        "{root},{k},{arm},{t},{s},{before},{after},{},{},{},{},{pulse},{pay},{},{},{},{}",
        proposal.0,
        proposal.1,
        a.0,
        a.1,
        u8::from(stay),
        scene.marker_on_left,
        scene.ties[0],
        scene.ties[1]
    )?;
    for site in scene.sites {
        write!(
            out,
            ",{},{},{}",
            u8::from(site.food),
            site.shadow,
            site.flip
        )?;
    }
    writeln!(out)
}

#[derive(Default, Clone, Copy, Debug, PartialEq)]
struct Score {
    new: u16,
    minor: u16,
    major: u16,
    coverage: u32,
    stay: u16,
    leave: u16,
}
fn assay(w: &World, h: &Mind, conv: Convention) -> Score {
    let free = assess(&h.evidence, w.b, conv, &w.bank, false);
    assert_eq!(free, assess(&h.copy, w.b, conv, &w.bank, false));
    let m = conv.informative;
    let freq = h.evidence.counts[m].map(|x| x.iter().flatten().sum::<u32>());
    let minor = usize::from(freq[0] >= freq[1]);
    let mut correct = [0; 2];
    let mut score = Score {
        new: free.new_choices,
        coverage: freq[minor],
        ..Default::default()
    };
    // Stage 13 pairs each food case with the trap case's flip.
    for (i, &scene) in w.bank.iter().enumerate() {
        let side = scene.side(m);
        let bit = 8 << side;
        if i & bit != 0 {
            continue;
        }
        for food in 0..2 {
            let mut paired = w.bank[i | (food * bit)];
            paired.sites[side].flip = scene.sites[side].flip;
            for (c, n) in correct.iter_mut().enumerate() {
                let pulse = paired.feedback(conv, m, c).pulse;
                let stay = h.evidence.stay_value(m, c, pulse) > 0.;
                assert_eq!(stay, h.copy.stay_value(m, c, pulse) > 0.);
                if stay == (food == 1) {
                    *n += 1;
                    if stay {
                        score.stay += 1
                    } else {
                        score.leave += 1
                    }
                }
            }
        }
    }
    score.minor = correct[minor];
    score.major = correct[1 - minor];
    score
}

#[derive(Default)]
struct Life {
    bouts: usize,
    death: usize,
    energy: i32,
    area: i32,
    pay: i32,
    debited: i32,
    spill: i32,
    loss: i32,
    change: [usize; 4],
    first: usize,
    ordinary: usize,
    slots: Vec<usize>,
    checkpoints: [Option<Score>; 4],
    eligible: usize,
    both: usize,
    ties: usize,
    unseen: usize,
    first_decision: usize,
    after_first: i32,
    first_probe: Option<trajectory::FirstProbe>,
    // Counts for reporting only. They never enter the timing table.
    reasons: [usize; 7],
}
impl Life {
    fn debit(&mut self, cost: i32) {
        self.debited += self.energy.min(cost);
        self.energy = (self.energy - cost).max(0);
        if self.energy == 0 {
            self.death = 1;
        }
    }
    fn settle(&mut self, pay: i32) {
        self.pay += pay;
        let raw = self.energy + pay;
        self.loss += (-raw).max(0);
        self.spill += (raw - 256).max(0);
        self.energy = raw.clamp(0, 256);
        if self.energy == 0 {
            self.death = 2;
        }
    }
}

enum Mode<'a> {
    Train(&'a mut Table),
    Frozen(&'a Table, &'a mut [u64; STATES]),
    Greedy,
    Rigid,
    Resume(&'a Table),
    Yoked(&'a [usize]),
    Reference,
    Spatial,
    Fork(&'a Table, &'a Mind, &'static str),
}
fn reserve(k: usize) -> i32 {
    if k & 2 == 0 { 64 } else { 192 }
}
fn price(k: usize) -> i32 {
    4 * (k as i32 & 1)
}

fn play(w: &World, k: usize, arm: &str, mode: Mode, trace: &mut impl Write) -> io::Result<Life> {
    simulate(w, k, arm, mode, Sensor::Legacy, None, None, trace)
}

// One physical transition and learning rule across studies. The audit can
// copy pre-decision states but never supplies information to the policy.
#[allow(clippy::too_many_arguments)]
fn simulate(
    w: &World,
    k: usize,
    arm: &str,
    mode: Mode,
    sensor: Sensor,
    audit: Option<&mut Audit>,
    snapshot: Option<&trajectory::Snapshot>,
    trace: &mut impl Write,
) -> io::Result<Life> {
    simulate_logged(w, k, arm, mode, sensor, audit, snapshot, trace, None)
}

#[allow(clippy::too_many_arguments)]
fn simulate_logged(
    w: &World,
    k: usize,
    arm: &str,
    mut mode: Mode,
    sensor: Sensor,
    mut audit: Option<&mut Audit>,
    snapshot: Option<&trajectory::Snapshot>,
    trace: &mut impl Write,
    mut recorder: Option<&mut Stage17Recorder>,
) -> io::Result<Life> {
    let (mut h, start, end) = match mode {
        Mode::Resume(_) => {
            let x = snapshot.unwrap();
            (x.h.clone(), x.t, x.t + 47)
        }
        Mode::Fork(_, h, _) => {
            let t = snapshot.map_or(33, |x| x.t);
            (h.clone(), t, t + 255)
        }
        _ => (w.pre.clone(), 1, H),
    };
    let measure = !matches!(mode, Mode::Train(_) | Mode::Fork(..) | Mode::Resume(_));
    let initial = snapshot.map_or(reserve(k), |x| x.energy);
    if sensor != Sensor::Legacy && snapshot.is_none() {
        h.errors = Errors::default();
    }
    let mut l = Life {
        energy: initial,
        ..Default::default()
    };
    let mut previous = None;
    let mut tokens = snapshot.map_or(64, |x| x.tokens);
    let input = match &mode {
        Mode::Train(q) => q.input,
        Mode::Frozen(q, _) => q.input,
        _ => Input::Full,
    };
    for t in start..=end {
        let d = w.draws[t - 1];
        let proposal = h.evidence.choose(d.scene.ties);
        let alt = 1 - proposal.0;
        let s = if sensor == Sensor::Legacy {
            state(
                input,
                l.energy,
                price(k),
                h.errors.score().unwrap(),
                h.visits[alt],
                tokens,
            )
        } else if let Sensor::Pairing(kind) = sensor {
            let (code, reason) = kind.read(&h.errors, price(k), w.b.root, t);
            l.reasons[reason] += 1;
            let exposure = match recorder.as_deref_mut() {
                Some(log) => log.before(w, t, &h, &l, tokens, proposal, reason),
                None => h.visits[alt],
            };
            Sensor::index(code, l.energy, price(k), exposure, tokens)
        } else {
            sensor.row(&h.errors, l.energy, price(k), h.visits[alt], tokens)
        };
        if let Some(log) = audit.as_deref_mut() {
            log.capture(w, t, &h, l.energy, tokens, s, proposal);
        }
        let mut omit = false;
        let slot = match &mut mode {
            Mode::Train(q) => {
                // Delay the preceding update until the next proposal is known.
                if let Some((old, a)) = previous {
                    q.update(old, a, 1. + 0.995 * q.q[s][q.action(s)]);
                }
                let a = if tokens == 0 {
                    0
                } else {
                    d.random.unwrap_or_else(|| q.action(s))
                };
                previous = Some((s, a));
                (a == 1).then_some(alt)
            }
            Mode::Frozen(q, occupancy) => {
                occupancy[s] += 1;
                if tokens > 0 {
                    l.eligible += 1;
                    l.both += usize::from(!q.n[s].contains(&0));
                    l.unseen += usize::from(q.n[s] == [0, 0]);
                    l.ties += usize::from(q.q[s][0] == q.q[s][1]);
                }
                (q.action(s) == 1).then_some(alt)
            }
            Mode::Greedy => None,
            Mode::Rigid => (tokens > 0 && (s / 9) % 2 == 0).then_some(alt),
            Mode::Resume(q) => (q.action(s) == 1).then_some(alt),
            Mode::Yoked(times) => (times.get(l.slots.len()) == Some(&t)).then_some(alt),
            Mode::Reference => d.slot.map(|_| alt),
            Mode::Spatial => d.slot,
            Mode::Fork(q, _, kind) => {
                let a = q.action(s);
                if t == start {
                    l.first_decision = a;
                    omit = *kind == "M";
                    (*kind != "F").then_some(alt)
                } else {
                    (a == 1).then_some(alt)
                }
            }
        };
        let a = if let Some(m) = slot {
            assert!(tokens > 0);
            tokens -= 1;
            l.slots.push(t);
            let c = d.cmd[m];
            l.change[(m ^ proposal.0) + 2 * (c ^ proposal.1)] += 1;
            (m, c)
        } else {
            proposal
        };
        let before = l.energy;
        l.bouts += 1;
        let fee = if a.0 != proposal.0 { price(k) } else { 0 };
        l.debit(2 + fee);
        let conv = w.convention(k, t);
        let obs = if l.energy > 0 {
            if t >= w.boundary && a.0 == w.b.new_marker() && l.first == 0 {
                l.first = t;
            }
            l.ordinary += usize::from(slot.is_none() && h.last != a.0);
            if let Some(log) = audit.as_deref_mut() {
                log.record(w, k, t, &h, before, a, slot.is_some());
            }
            let (obs, error) = h.observe(d.scene, conv, a, omit);
            if obs.2 {
                l.settle(i32::from(obs.1));
            }
            if matches!(sensor, Sensor::Pairing(_)) {
                // M retains the physical observation in the timing window.
                trajectory::attribution::push(
                    &mut h.errors,
                    l.energy - before,
                    slot.is_some(),
                    if obs.2 { obs.1 } else { 0 },
                );
            } else {
                sensor.advance(&mut h.errors, error, l.energy - before, fee, omit);
            }
            Some(obs)
        } else {
            None
        };
        if let Some(log) = recorder.as_deref_mut() {
            log.after(w, t, &mut h, &l, tokens, proposal, a, obs);
        }
        if t == start {
            l.after_first = l.energy;
            if snapshot.is_some() {
                l.first_probe = Some(trajectory::FirstProbe {
                    a,
                    obs,
                    tokens,
                    energy: l.energy,
                    delta: h.errors.sum,
                });
            }
        }
        l.area += l.energy;
        if w.sample {
            write_trace(
                trace, w.b.root, k, arm, t, d.scene, s, proposal, a, obs, before, l.energy,
            )?;
        }
        if l.death != 0 || t == end {
            if let Mode::Train(q) = &mut mode {
                let (s, a) = previous.unwrap();
                q.update(s, a, f64::from(u8::from(l.death == 0)));
            }
            if l.death != 0 {
                break;
            }
        }
        if measure && matches!(t, 64 | 256 | 1024 | 4096) {
            l.checkpoints[(t.trailing_zeros() / 2 - 3) as usize] = Some(assay(w, &h, conv));
        }
    }
    assert_eq!(l.energy, initial - l.debited + l.pay + l.loss - l.spill);
    assert_eq!(l.slots.len(), l.change.iter().sum::<usize>());
    Ok(l)
}

fn block(root: u64, cell: usize) -> Block {
    Block {
        root,
        old_marker: cell / 2,
        polarity: cell % 2,
    }
}
fn table_rows(
    out: &mut Writer,
    i: usize,
    arm: &str,
    epoch: usize,
    q: &Table,
    occ: &[u64; STATES],
) -> io::Result<()> {
    for (s, visits) in occ.iter().enumerate() {
        writeln!(
            out,
            "{i},{arm},{epoch},{s},{},{},{},{},{visits}",
            q.q[s][0], q.q[s][1], q.n[s][0], q.n[s][1]
        )?;
    }
    Ok(())
}
struct Files {
    lives: Writer,
    slots: Writer,
    scores: Writer,
    forks: Writer,
    trace: Writer,
    training: Writer,
    tables: Writer,
}
impl Files {
    fn new(dir: &Path, i: usize) -> io::Result<Self> {
        Self::with_header(dir, i, "root,context,d,F,X,M,post_F,post_X")
    }
    fn with_header(dir: &Path, i: usize, header: &str) -> io::Result<Self> {
        let open = |name: &str, header: &str| -> io::Result<Writer> {
            let mut f = Writer::new(File::create(dir.join(format!("{i:03}-{name}.csv")))?);
            writeln!(f, "{header}")?;
            Ok(f)
        };
        Ok(Self {
            lives: open(
                "lives",
                "root,old,polarity,boundary,context,arm,donor,bouts,death,energy,area,pay,debit,spill,loss,neither,marker,command,both,first,ordinary,eligible,sampled,ties,unseen,initial_new,final_new",
            )?,
            slots: open("slots", "root,context,arm,times")?,
            scores: open(
                "scores",
                "root,context,arm,t,new,minor,major,coverage,stay,leave",
            )?,
            forks: open("forks", header)?,
            trace: open(
                "trace",
                "root,context,arm,t,state,before,after,proposed,proposed_command,marker,command,pulse,payout,stay,left,tie0,tie1,food0,shadow0,flip0,food1,shadow1,flip1",
            )?,
            training: open(
                "training",
                "root,old,polarity,context,boundary,arm,bouts,death,slots",
            )?,
            tables: open("tables", "controller,arm,epoch,state,q0,q1,n0,n1,occupancy")?,
        })
    }
    fn flush(&mut self) -> io::Result<()> {
        for f in [
            &mut self.lives,
            &mut self.slots,
            &mut self.scores,
            &mut self.forks,
            &mut self.trace,
            &mut self.training,
            &mut self.tables,
        ] {
            f.flush()?;
        }
        Ok(())
    }
    fn score(&mut self, r: u64, k: usize, arm: &str, t: usize, s: Score) -> io::Result<()> {
        writeln!(
            self.scores,
            "{r},{k},{arm},{t},{},{},{},{},{},{}",
            s.new, s.minor, s.major, s.coverage, s.stay, s.leave
        )
    }
    fn record(
        &mut self,
        w: &World,
        k: usize,
        arm: &str,
        l: &Life,
        initial: Score,
        donor: u64,
    ) -> io::Result<()> {
        let b = w.b;
        let r = b.root;
        let [none, m, c, both] = l.change;
        let end = l.checkpoints[3].map_or(-1, |s| i32::from(s.new));
        writeln!(
            self.lives,
            "{r},{},{},{},{k},{arm},{donor},{},{},{},{},{},{},{},{},{none},{m},{c},{both},{},{},{},{},{},{},{},{end}",
            b.old_marker,
            b.polarity,
            w.boundary,
            l.bouts,
            l.death,
            l.energy,
            l.area,
            l.pay,
            l.debited,
            l.spill,
            l.loss,
            l.first,
            l.ordinary,
            l.eligible,
            l.both,
            l.ties,
            l.unseen,
            initial.new
        )?;
        write!(self.slots, "{r},{k},{arm},")?;
        let mut last = 0;
        for t in &l.slots {
            write!(self.slots, "{:x}.", t - last)?;
            last = *t;
        }
        writeln!(self.slots)?;
        for (t, s) in [64, 256, 1024, H].into_iter().zip(l.checkpoints) {
            if let Some(score) = s {
                self.score(r, k, arm, t, score)?;
            }
        }
        Ok(())
    }
}

fn panel(dir: &Path, i: usize) -> io::Result<()> {
    let mut files = Files::new(dir, i)?;
    let mut train: Vec<_> = (0..256).map(|x| x % 32).collect();
    shuffle(&mut train, &mut SplitMix64(142014 + i as u64));
    let mut tables = [Input::Full, Input::NoEnergy, Input::NoPrice].map(Table::new);
    let labels = ["L", "E", "P"];
    for (name, q) in labels.into_iter().zip(&tables) {
        table_rows(&mut files.tables, i, name, 0, q, &[0; STATES])?;
    }
    let mut halfway = tables.clone();
    for (j, cell) in train.into_iter().enumerate() {
        let b = block(200000 + (256 * i + j) as u64, cell / 8);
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
    shuffle(&mut cells, &mut SplitMix64(142015 + i as u64));
    let mut seen = [0; 2];
    let mut groups: [Vec<_>; 4] = Default::default();
    for (j, cell) in cells.into_iter().enumerate() {
        let b = block(240000 + (256 * i + j) as u64, cell);
        let sample = i == 0 && seen[b.old_marker] < 8;
        seen[b.old_marker] += 1;
        groups[cell].push((b, sample));
    }
    let mut occ = [[0; STATES]; 3];
    let mut mid_occ = [[0; STATES]; 3];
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
                    let l = play(
                        w,
                        k,
                        "L",
                        Mode::Frozen(&tables[0], &mut occ[0]),
                        &mut files.trace,
                    )?;
                    files.record(w, k, "L", &l, *pre, 0)?;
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
                    for idx in 0..3 {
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
                        let name = ["L64", "E64", "P64"][idx];
                        let l = play(
                            w,
                            k,
                            name,
                            Mode::Frozen(&halfway[idx], &mut mid_occ[idx]),
                            &mut files.trace,
                        )?;
                        files.record(w, k, name, &l, *pre, 0)?;
                    }
                    let h = w.protected(k, &mut files.trace)?;
                    let mut fork =
                        |arm| play(w, k, arm, Mode::Fork(&tables[0], &h, arm), &mut files.trace);
                    let f = fork("F")?;
                    let x = fork("X")?;
                    let m = fork("M")?;
                    assert_eq!(f.first_decision, x.first_decision);
                    assert_eq!(x.first_decision, m.first_decision);
                    assert_eq!(x.after_first, m.after_first);
                    writeln!(
                        files.forks,
                        "{},{k},{},{},{},{},{},{}",
                        w.b.root,
                        f.first_decision,
                        f.bouts,
                        x.bouts,
                        m.bouts,
                        f.after_first,
                        x.after_first
                    )?;
                }
            }
        }
    }
    for j in 0..3 {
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
    files.flush()
}

/// Each worker owns complete controller panels. Output ordering is independent of thread count.
pub fn run(dir: &Path) -> io::Result<()> {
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
    fn disjoint_streams_and_stage13_bridge() {
        let mut keys = std::collections::HashSet::new();
        for key in [
            SWITCH,
            COMMAND,
            TRAIN,
            0x67bf_1b27_a1ce_0362,
            0x7842_c6ba_e250_0931,
            0xfb92_2e28_60fc_49a3,
        ] {
            assert!(keys.insert(key >> 20));
        }
        for i in 0..4 {
            let b = block(909100 + i, i as usize);
            let w = World::new(b, false, &mut io::sink()).unwrap();
            let mut streams = Streams::new(b.root);
            let mut h = History::default();
            for _ in 0..512 {
                let (scene, replay) = streams.next();
                probe_in_bout(&mut h, scene, b.convention(Phase::Acquisition), replay);
            }
            assert_eq!(h.active.counts, w.pre.evidence.counts);
            let mut c = SplitMix64(b.root ^ COMMAND);
            let mut rng = SplitMix64(b.root ^ TRAIN);
            for d in &w.draws {
                assert_eq!(streams.next().0, d.scene);
                assert_eq!(d.cmd, [bit(&mut c), bit(&mut c)]);
                assert_eq!(
                    d.random,
                    (rng.next() < u64::MAX / 10).then_some(bit(&mut rng))
                );
            }
            assert_eq!(w.draws.iter().filter(|d| d.slot == Some(0)).count(), 32);
            assert_eq!(w.draws.iter().filter(|d| d.slot == Some(1)).count(), 32);
            let conv = w.convention(0, 0);
            let score = assay(&w, &w.pre, conv);
            let mut donor = Donor::default();
            donor.state.learners.active = h.active.clone();
            donor.copy = h.active.clone();
            let perm = Permuted {
                learner: h.active,
                changed: [0; 2],
            };
            struct Rows(Vec<Snapshot>);
            impl Recorder for Rows {
                fn snapshot(&mut self, row: Snapshot) {
                    self.0.push(row);
                }
            }
            let mut rows = Rows(Vec::new());
            TestBank {
                block: b,
                scenes: w.bank,
            }
            .snapshot(Phase::Acquisition, 0, &donor, &perm, &mut rows);
            assert_eq!(score.new, rows.0[0].free[0].new_choices);
            assert_eq!(
                score.minor + score.major,
                u16::from(rows.0[0].scores[0].correct())
            );
        }
    }
    #[test]
    fn clipping_and_fatal_boundaries() {
        for energy in [2, 4, 6] {
            let mut l = Life {
                energy,
                ..Default::default()
            };
            l.debit(6);
            assert_eq!((l.death, l.energy, l.debited), (1, 0, energy));
        }
        let mut l = Life {
            energy: 252,
            ..Default::default()
        };
        l.settle(12);
        assert_eq!((l.energy, l.spill), (256, 8));
        l.energy = 8;
        l.settle(-12);
        assert_eq!((l.energy, l.loss, l.death), (0, 4, 2));
    }
    #[test]
    fn masks_budget_and_forks() {
        for e in [1, 32, 33, 64, 65, 128, 129, 256] {
            assert_eq!(
                state(Input::NoEnergy, e, 4, 0.1, 7, 16),
                state(Input::NoEnergy, 1, 4, 0.1, 7, 16)
            );
            assert_eq!(
                state(Input::NoPrice, e, 4, 0.2, 32, 64),
                state(Input::NoPrice, e, 0, 0.2, 32, 64)
            );
        }
        let w = World::new(block(909500, 1), false, &mut io::sink()).unwrap();
        let mut q = Table::new(Input::Full);
        let mut sink = io::sink();
        let g = play(&w, 2, "G", Mode::Greedy, &mut sink).unwrap();
        let zero = play(&w, 2, "L", Mode::Frozen(&q, &mut [0; STATES]), &mut sink).unwrap();
        assert_eq!(
            (g.bouts, g.energy, g.checkpoints),
            (zero.bouts, zero.energy, zero.checkpoints)
        );
        q.q.fill([0., 1.]);
        let l = play(&w, 2, "L", Mode::Frozen(&q, &mut [0; STATES]), &mut sink).unwrap();
        assert_eq!(l.slots.len(), l.bouts.min(64));
        let y = play(&w, 2, "Y", Mode::Yoked(&l.slots), &mut sink).unwrap();
        assert_eq!(
            (l.area, l.first, l.checkpoints),
            (y.area, y.first, y.checkpoints)
        );
        let h = w.protected(2, &mut sink).unwrap();
        let original = h.evidence.counts;
        let mut m = h.clone();
        let count = h.errors.count;
        m.perceive(w.draws[32].scene, w.convention(2, 33), (0, 1), true);
        assert_eq!(m.evidence.counts, original);
        assert_eq!(m.errors.count, count);
        for f in ["F", "X", "M"] {
            play(&w, 2, f, Mode::Fork(&q, &h, f), &mut sink).unwrap();
            assert_eq!(h.evidence.counts, original);
        }
    }
}
