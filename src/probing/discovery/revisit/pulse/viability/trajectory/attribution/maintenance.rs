//! Stage 17. Only the exposure bit enters the shared timing table. The
//! recorder owns evaluator-only copies, never consulted by the controller.
use super::*;
pub mod handoff;
const ARM: [&str; 8] = ["H", "A", "D", "H1", "K", "Y", "G", "R"];
const RECENT: usize = 256;
const PAIR: Sensor = Sensor::Pairing(Kind::Actual);
type Action = (usize, usize);
type Obs = Option<(usize, i16, bool)>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Physical,
    Lifetime,
    Intervention,
    Present,
}
fn view(arm: &str) -> View {
    match arm {
        "A" | "AA" | "HA" => View::Lifetime,
        "D" => View::Intervention,
        "H1" => View::Present,
        _ => View::Physical,
    }
}
// Stage 16 uses bits 0..7. Bit 8 stores physical identity, including leaves.
// The preceding eleven completed probes exclude the event about to expire.
fn recent(hist: &Errors, i: usize) -> usize {
    hist.recent[(hist.count - 1 - i) % 12] as usize
}
fn exposure(v: View, h: &Mind, alt: usize) -> usize {
    let bit = match v {
        View::Lifetime => return h.visits[alt],
        View::Present => true,
        View::Physical => (0..11.min(h.errors.count)).any(|i| recent(&h.errors, i) / RECENT == alt),
        View::Intervention => (0..11.min(h.errors.count)).any(|i| recent(&h.errors, i) & 32 != 0),
    };
    // Reuse the original binary >=8 projection.
    8 * usize::from(bit)
}
fn choice(w: &World, h: &Mind) -> i32 {
    assert_eq!(h.copy.counts, h.evidence.counts);
    w.bank
        .iter()
        .map(|s| i32::from(h.evidence.choose(s.ties).0 == w.b.new_marker()))
        .sum()
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Event {
    proposal: Action,
    a: Action,
    obs: Obs,
    energy: i32,
    tokens: usize,
}
impl Event {
    fn cell(self) -> usize {
        let (pulse, pay, _) = self.obs.unwrap();
        self.a.0 * 8 + self.a.1 * 4 + pulse * 2 + usize::from(pay > 0)
    }
}
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Window {
    n: usize,
    m: usize,
    r: usize,
    c: usize,
    energy: i32,
    tokens: usize,
    new: i32,
    reason: usize,
}
impl Window {
    fn capture(events: &[Event], energy: i32, tokens: usize, new: i32, reason: usize) -> Self {
        let mut x = Self {
            energy,
            tokens,
            new,
            reason,
            ..Default::default()
        };
        for e in events.iter().rev().take(12) {
            x.m |= e.a.0 << x.n;
            x.r |= (e.a.0 ^ e.proposal.0) << x.n;
            x.c |= e.a.1 << x.n;
            x.n += 1;
        }
        x
    }
    fn ready(self) -> bool {
        self.energy > 0
            && self.tokens > 0
            && self.n == 12
            && (1..4095).contains(&self.m)
            && (1..4095).contains(&self.r)
    }
}
#[derive(Default)]
struct Prefix {
    x: Option<Snapshot>,
    events: Vec<Event>,
    ready_sum: usize,
    expiry: [usize; 5],
}
#[derive(Default, Debug, PartialEq)]
struct Future {
    events: Vec<Event>,
    new: Option<i32>,
    first: usize,
}
impl Future {
    fn outcome(&self) -> [i32; 4] {
        [
            self.new.unwrap_or(-1),
            self.first as i32,
            self.events.len() as i32,
            self.events.last().map_or(0, |e| e.energy),
        ]
    }
}
pub(in crate::probing::discovery::revisit::pulse::viability) struct Recorder {
    v: View,
    main: bool,
    train: bool,
    prefix: Prefix,
    win: [Window; 4],
    future: Future,
    end: Option<Mind>,
    expiring: bool,
    fee: i32,
}
impl Recorder {
    fn new(arm: &str, main: bool, train: bool, k: usize) -> Self {
        Self {
            v: view(arm),
            main,
            train,
            prefix: Prefix::default(),
            win: [Window::default(); 4],
            future: Future::default(),
            end: None,
            expiring: false,
            fee: price(k),
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub(in crate::probing::discovery::revisit::pulse::viability) fn before(
        &mut self,
        w: &World,
        t: usize,
        h: &Mind,
        l: &Life,
        tokens: usize,
        p: Action,
        reason: usize,
    ) -> usize {
        let alt = p.0 ^ 1;
        let value = exposure(self.v, h, alt);
        if self.main && t <= w.boundary + 256 {
            let b = w.boundary;
            if t < b {
                let win = Window::capture(&self.prefix.events, l.energy, tokens, 0, reason);
                self.prefix.ready_sum += usize::from(win.ready());
            }
            self.expiring = t <= b
                && tokens > 0
                && h.errors.count >= 12
                && recent(&h.errors, 11) / RECENT == alt
                && exposure(View::Physical, h, alt) == 0;
            if let Some(i) = [b, b + 12, b + 48, b + 256].iter().position(|&u| t == u) {
                let new = choice(w, h);
                self.win[i] = Window::capture(&self.prefix.events, l.energy, tokens, new, reason);
                if i == 0 {
                    let code = Kind::Actual.read(&h.errors, self.fee, 0, 0).0;
                    self.prefix.x = Some(Snapshot {
                        h: h.clone(),
                        energy: l.energy,
                        tokens,
                        t,
                        s: Sensor::index(code, l.energy, self.fee, value, tokens),
                        proposal: p,
                    });
                }
            }
        }
        value
    }
    #[allow(clippy::too_many_arguments)]
    pub(in crate::probing::discovery::revisit::pulse::viability) fn after(
        &mut self,
        w: &World,
        t: usize,
        h: &mut Mind,
        l: &Life,
        tokens: usize,
        p: Action,
        a: Action,
        obs: Obs,
    ) {
        if obs.is_some() {
            let hist = &mut h.errors;
            hist.recent[(hist.count - 1) % 12] += (RECENT * a.0) as f64;
        }
        if self.train || t > w.boundary + 255 {
            return;
        }
        let e = Event {
            proposal: p,
            a,
            obs,
            energy: l.energy,
            tokens,
        };
        if self.main {
            self.prefix.events.push(e);
            if self.expiring {
                let x = &mut self.prefix.expiry;
                x[0] += 1;
                if p.0 != a.0 {
                    x[1] += 1;
                    x[2] += usize::from(
                        Window::capture(&self.prefix.events, l.energy, tokens, 0, 0).ready(),
                    );
                    x[3] += usize::from(obs.is_none());
                    x[4] += usize::from(l.death != 0);
                }
            }
        }
        if (w.boundary..w.boundary + 48).contains(&t) {
            self.future.events.push(e);
            if l.death != 0 || t == w.boundary + 47 {
                self.future.new = (l.death == 0).then(|| choice(w, h));
                self.future.first = l.first;
                self.end = Some(h.clone());
            }
        } else if t < w.boundary && l.death != 0 {
            self.end = Some(h.clone());
        }
    }
}
fn same_prefix(w: &World, a: &Recorder, b: &Recorder) {
    let n = w.boundary - 1;
    assert_eq!(a.win[0], b.win[0]);
    assert!(
        a.prefix
            .events
            .iter()
            .take(n)
            .eq(b.prefix.events.iter().take(n))
    );
    match (&a.prefix.x, &b.prefix.x) {
        (Some(x), Some(y)) => {
            equal_minds(&x.h, &y.h);
            assert_eq!(
                (x.s, x.proposal, x.tokens, x.energy),
                (y.s, y.proposal, y.tokens, y.energy)
            );
        }
        (None, None) => equal_minds(a.end.as_ref().unwrap(), b.end.as_ref().unwrap()),
        _ => panic!("pre-boundary survival differs"),
    }
}
fn writer(dir: &Path, i: usize, name: &str, header: &str) -> io::Result<Writer> {
    let mut f = Writer::new(File::create(dir.join(format!("{i:03}-{name}.csv")))?);
    writeln!(f, "{header}")?;
    Ok(f)
}
struct Archive {
    core: Files,
    windows: Writer,
    bits: Writer,
    copies: Writer,
    charge: Writer,
}
impl Archive {
    fn new(dir: &Path, i: usize) -> io::Result<Self> {
        Ok(Self {
            core: Files::with_header(
                dir,
                i,
                "root,setting,reason,recent_time,recent_cell,older_time,older_cell",
            )?,
            windows: writer(
                dir,
                i,
                "windows",
                "root,context,arm,offset,new,energy,tokens,n,markers,actions,commands,reason",
            )?,
            bits: writer(
                dir,
                i,
                "bits",
                "root,setting,epoch,actual,row0,action0,gap0,n00,n01,action1,gap1,n10,n11",
            )?,
            copies: writer(
                dir,
                i,
                "copies",
                "root,setting,copy,preference,rnew,rfirst,rbouts,renergy,snew,sfirst,sbouts,senergy",
            )?,
            charge: writer(
                dir,
                i,
                "charge",
                "root,setting,branch,mode,mask,end,bouts,death,debit,pay,spill,loss,tokens",
            )?,
        })
    }
    fn flush(&mut self) -> io::Result<()> {
        for f in [
            &mut self.windows,
            &mut self.bits,
            &mut self.copies,
            &mut self.charge,
        ] {
            f.flush()?;
        }
        self.core.flush()
    }
    fn record(&mut self, w: &World, k: usize, arm: &str, a: &Recorder, l: &Life) -> io::Result<()> {
        let r = w.b.root;
        for (i, offset) in [0, 12, 48, 256].into_iter().enumerate() {
            let x = a.win[i];
            assert_eq!(x.energy > 0, l.bouts >= w.boundary + offset);
            if i == 2 {
                assert_eq!(a.future.new, (x.energy > 0).then_some(x.new));
            }
            if k >= 4 && i == 0 {
                continue;
            }
            let new = if x.energy == 0 { -1 } else { x.new };
            writeln!(
                self.windows,
                "{r},{k},{arm},{offset},{new},{},{},{},{},{},{},{}",
                x.energy, x.tokens, x.n, x.m, x.r, x.c, x.reason
            )?;
        }
        Ok(())
    }
}
// Acquisition is reconstructed off-line for older matching. It never enters
// the challenge history or the learner's exposure sensor.
fn acquisition(w: &World) -> Vec<Event> {
    let mut stream = Streams::new(w.b.root);
    let mut h = Mind::default();
    let events = (0..512)
        .map(|_| {
            let scene = stream.next().0;
            let a = h.evidence.choose(scene.ties);
            let obs = h.perceive(scene, w.b.convention(Phase::Acquisition), a, false);
            Event {
                proposal: a,
                a,
                obs: Some(obs),
                energy: 0,
                tokens: 0,
            }
        })
        .collect();
    equal_minds(&h, &w.pre);
    events
}
fn omit(x: &Snapshot, e: Event) -> Snapshot {
    let mut z = x.clone();
    let (p, y, _) = e.obs.unwrap();
    for learner in [&mut z.h.evidence, &mut z.h.copy] {
        let n = &mut learner.counts[e.a.0][e.a.1][p][usize::from(y > 0)];
        *n = n.checked_sub(1).unwrap();
        let count = learner
            .counts
            .iter()
            .flatten()
            .flatten()
            .flatten()
            .sum::<u32>();
        assert_eq!(count as usize + 1, x.h.visits.iter().sum::<usize>());
    }
    z
}
#[allow(clippy::too_many_arguments)]
fn continuation(
    w: &World,
    k: usize,
    tag: &str,
    x: &Snapshot,
    q: &Table,
    check: Option<&[Recorder; 2]>,
    out: &mut Archive,
) -> io::Result<[Future; 2]> {
    write!(out.copies, "{},{k},{tag},{}", w.b.root, choice(w, &x.h))?;
    let mut pair = [Future::default(), Future::default()];
    for (j, f) in pair.iter_mut().enumerate() {
        let context = k + j * 4;
        let mut a = Recorder::new(tag, false, false, context);
        simulate_logged(
            w,
            context,
            tag,
            Mode::Resume(q),
            PAIR,
            None,
            Some(x),
            &mut out.core.trace,
            Some(&mut a),
        )?;
        if let Some(logs) = check {
            assert_eq!(logs[j].future, a.future);
            equal_minds(logs[j].end.as_ref().unwrap(), a.end.as_ref().unwrap());
        }
        *f = a.future;
        for n in f.outcome() {
            write!(out.copies, ",{n}")?;
        }
    }
    writeln!(out.copies)?;
    Ok(pair)
}
fn fee_audit(w: &World, k: usize, a: &Recorder, x: &Snapshot, out: &mut Writer) -> io::Result<()> {
    if a.win[1].energy == 0 {
        return Ok(());
    }
    let mask = a
        .future
        .events
        .iter()
        .take(12)
        .enumerate()
        .fold(0u16, |z, (i, e)| {
            z | (u16::from(e.a.0 != e.proposal.0) << i)
        });
    for j in 0..2 {
        let ctx = k + 4 * j;
        let paid = replay(w, ctx, x, mask, false);
        let free = replay(w, ctx, x, mask, true);
        let ordinary = replay(w, ctx, x, 0, false);
        if j == 0 {
            assert_eq!(paid.steps.len(), 12);
            for (s, e) in paid.steps.iter().zip(&a.future.events) {
                assert_eq!((s.a, s.obs, s.energy), (e.a, e.obs, e.energy));
            }
            assert_eq!(paid.tokens, a.win[1].tokens);
        }
        if mask == 0 {
            assert_eq!(paid.steps, ordinary.steps);
        }
        if price(k) == 0 {
            assert_eq!(paid.steps, free.steps);
        }
        for (p, f) in paid.steps.iter().zip(&free.steps) {
            assert_eq!(p.a, f.a);
            if p.obs.is_some() {
                assert_eq!(p.obs, f.obs);
            }
            assert!(p.energy <= f.energy);
        }
        for (name, run) in [("paid", paid), ("ordinary", ordinary), ("waived", free)] {
            let l = run.life;
            writeln!(
                out,
                "{},{k},{j},{name},{mask},{},{},{},{},{},{},{},{}",
                w.b.root, l.energy, l.bouts, l.death, l.debited, l.pay, l.spill, l.loss, run.tokens
            )?;
        }
    }
    Ok(())
}
struct Models {
    zero: Table,
    mid: [Table; 3],
    q: [Table; 3],
    occ: [[u64; STATES]; 4],
}
fn diagnostics(
    w: &World,
    k: usize,
    logs: &[Recorder; 2],
    acq: &[Event],
    arm: &str,
    models: &Models,
    out: &mut Archive,
) -> io::Result<()> {
    let a = &logs[0];
    let root = w.b.root;
    let [h, reference, _] = &models.q;
    if arm == "A" {
        if let Some(x) = &a.prefix.x {
            continuation(w, k, "AA", x, reference, Some(logs), out)?;
            continuation(w, k, "AH", x, h, None, out)?;
        }
        return Ok(());
    }
    let Some(x) = &a.prefix.x else {
        writeln!(out.core.forks, "{root},{k},dead,0,-1,0,-1")?;
        return Ok(());
    };
    continuation(w, k, "HH", x, h, Some(logs), out)?;
    continuation(w, k, "HA", x, reference, None, out)?;
    fee_audit(w, k, a, x, &mut out.charge)?;
    let actual = x.s / 9 % 2;
    let row = x.s - actual * 9;
    for (epoch, q) in [(0, &models.zero), (64, &models.mid[0]), (256, h)] {
        write!(out.bits, "{root},{k},{epoch},{actual},{row}")?;
        for s in [row, row + 9] {
            let [n, m] = q.n[s];
            write!(
                out.bits,
                ",{},{},{n},{m}",
                q.action(s),
                q.q[s][1] - q.q[s][0]
            )?;
        }
        writeln!(out.bits)?;
    }
    if !a.win[0].ready() || a.win[0].new >= 16 {
        let reason = if x.tokens == 0 {
            "exhausted"
        } else if x.t <= 12 {
            "short"
        } else if !a.win[0].ready() {
            "coverage"
        } else {
            "preference"
        };
        writeln!(out.core.forks, "{root},{k},{reason},0,-1,0,-1")?;
        return Ok(());
    }
    let prefix = &a.prefix.events[..x.t - 1];
    let cut = prefix.len() - 12;
    let (i, &recent) = prefix
        .iter()
        .enumerate()
        .skip(cut)
        .rev()
        .find(|(_, e)| e.a.0 == w.b.new_marker())
        .unwrap();
    let minus = continuation(w, k, "minus", &omit(x, recent), h, None, out)?;
    let older = acq
        .iter()
        .chain(&prefix[..cut])
        .enumerate()
        .filter(|(_, e)| e.a == recent.a)
        .last();
    let (time, cell) = if let Some((j, &event)) = older {
        let pair = continuation(w, k, "older", &omit(x, event), h, None, out)?;
        if event.cell() == recent.cell() {
            assert_eq!(pair, minus);
        }
        (j as i32 + 1 - 512, event.cell() as i32)
    } else {
        (0, -1)
    };
    writeln!(
        out.core.forks,
        "{root},{k},eligible,{},{},{time},{cell}",
        i + 1,
        recent.cell()
    )?;
    Ok(())
}
fn train(dir: &mut Files, i: usize) -> io::Result<Models> {
    let mut cells: Vec<_> = (0..256).map(|x| x % 32).collect();
    shuffle(&mut cells, &mut SplitMix64(1900000 + i as u64));
    let zero = Table::new(Input::Full);
    let mut q = [Input::Full; 3].map(Table::new);
    let mut mid = q.clone();
    for (j, cell) in cells.into_iter().enumerate() {
        let b = block(500000 + (i * 256 + j) as u64, cell / 8);
        let w = World::new(b, false, &mut dir.trace)?;
        let k = cell % 8;
        for (name, tab) in ARM.into_iter().zip(&mut q) {
            let mut log = Recorder::new(name, false, true, k);
            let l = simulate_logged(
                &w,
                k,
                name,
                Mode::Train(tab),
                PAIR,
                None,
                None,
                &mut dir.trace,
                Some(&mut log),
            )?;
            writeln!(
                dir.training,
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
            mid = q.clone();
        }
    }
    Ok(Models {
        zero,
        mid,
        q,
        occ: [[0; STATES]; 4],
    })
}
fn run_pair(
    worlds: &[(World, Score, Vec<Event>)],
    k: usize,
    models: &mut Models,
    out: &mut Archive,
    stats: &mut Writer,
) -> io::Result<()> {
    let mut sham = [Vec::new(), Vec::new()];
    for (idx, name) in ARM.into_iter().enumerate() {
        for (j, (w, pre, acq)) in worlds.iter().enumerate() {
            let r = w.b.root;
            let donor = if name == "Y" {
                worlds[1 - j].0.b.root
            } else {
                0
            };
            let mut logs = [0, 1].map(|_| Recorder::new(name, true, false, k));
            for (branch, log) in logs.iter_mut().enumerate() {
                let ctx = k + branch * 4;
                let mode = match name {
                    "K" => Mode::Rigid,
                    "Y" => Mode::Yoked(&sham[1 - j]),
                    "G" => Mode::Greedy,
                    "R" => Mode::Reference,
                    _ => Mode::Frozen(
                        &models.q[if idx == 3 { 0 } else { idx }],
                        &mut models.occ[idx],
                    ),
                };
                let l = simulate_logged(
                    w,
                    ctx,
                    name,
                    mode,
                    PAIR,
                    None,
                    None,
                    &mut out.core.trace,
                    Some(log),
                )?;
                assert!(l.slots.len() <= 64);
                if name == "H" && branch == 1 {
                    sham[j] = l.slots.clone();
                }
                let planned = if name == "Y" { &sham[1 - j] } else { &l.slots };
                assert_eq!(
                    l.slots,
                    planned[..planned.partition_point(|&t| t <= l.bouts)]
                );
                let before = |v: &[usize]| v.partition_point(|&t| t < w.boundary);
                let base = 2 * l.bouts as i32;
                assert!(l.debited >= base);
                write!(
                    stats,
                    "{r},{ctx},{name},{},{},{},{},{},{}",
                    log.prefix.ready_sum,
                    before(&l.slots),
                    planned.len(),
                    before(planned),
                    base,
                    l.debited - base
                )?;
                for v in log.prefix.expiry.into_iter().chain(l.reasons) {
                    write!(stats, ",{v}")?;
                }
                writeln!(stats)?;
                out.record(w, ctx, name, log, &l)?;
                out.core.record(w, ctx, name, &l, *pre, donor)?;
            }
            same_prefix(w, &logs[0], &logs[1]);
            if matches!(name, "H" | "A") {
                diagnostics(w, k, &logs, acq, name, models, out)?;
            }
        }
    }
    Ok(())
}
fn assignments(i: usize) -> [Vec<(Block, bool)>; 4] {
    let mut cells: Vec<_> = (0..256).map(|x| x % 4).collect();
    shuffle(&mut cells, &mut SplitMix64(2000000 + i as u64));
    let mut groups: [Vec<_>; 4] = Default::default();
    let mut seen = [false; 2];
    for (j, c) in cells.into_iter().enumerate() {
        let b = block(540000 + (i * 256 + j) as u64, c);
        groups[c].push((b, !seen[b.old_marker]));
        seen[b.old_marker] = true;
    }
    groups
}
fn panel(dir: &Path, i: usize) -> io::Result<()> {
    let mut out = Archive::new(dir, i)?;
    let mut stats = writer(
        dir,
        i,
        "stats",
        "root,context,arm,ready_sum,before,planned,planned_before,base,fee,expiring,refresh,restored,failed,collapsed,warm,stable,unmixed,tie,lower,higher,neutral",
    )?;
    let mut models = train(&mut out.core, i)?;
    for group in assignments(i) {
        assert_eq!(group.len(), 64);
        for pair in group.chunks_exact(2) {
            let mut worlds = Vec::new();
            for &(b, sample) in pair {
                let w = World::new(b, sample, &mut out.core.trace)?;
                let pre = assay(&w, &w.pre, w.convention(0, 0));
                let acq = acquisition(&w);
                out.core.score(b.root, 8, "pre", 0, pre)?;
                worlds.push((w, pre, acq));
            }
            for k in 0..4 {
                run_pair(&worlds, k, &mut models, &mut out, &mut stats)?;
            }
        }
    }
    for (j, name) in ARM[..3].iter().enumerate() {
        table_rows(&mut out.core.tables, i, name, 0, &models.zero, &[0; STATES])?;
        table_rows(
            &mut out.core.tables,
            i,
            name,
            64,
            &models.mid[j],
            &[0; STATES],
        )?;
        table_rows(
            &mut out.core.tables,
            i,
            name,
            256,
            &models.q[j],
            &models.occ[j],
        )?;
    }
    table_rows(
        &mut out.core.tables,
        i,
        "H1",
        256,
        &models.q[0],
        &models.occ[3],
    )?;
    stats.flush()?;
    out.flush()
}
pub fn run(dir: &Path) -> io::Result<()> {
    workers(dir, panel)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn budgets_and_namespaces() {
        assert_eq!((STATES, 2 * STATES), (144, 288));
        assert_eq!(std::mem::size_of::<Errors>(), 16 * 8 + 16);
        assert_eq!(std::mem::size_of::<Table>(), 288 * 12 + 8);
        let mut roots = std::collections::HashSet::new();
        for range in [
            0u64..472768,
            500000..532768,
            540000..572768,
            1500000..1500128,
            1600000..1600128,
            1700000..1700128,
            1800000..1800128,
            1900000..1900128,
            2000000..2000128,
        ] {
            for n in range {
                assert!(roots.insert(n));
            }
        }
        for i in 0..128 {
            let groups = assignments(i);
            assert_eq!(groups, assignments(i));
            assert_eq!(groups.iter().flatten().filter(|x| x.1).count(), 2);
            for (j, g) in groups.iter().enumerate() {
                assert_eq!(g.len(), 64);
                for pair in g.chunks_exact(2) {
                    assert!(pair[0].0.root < pair[1].0.root);
                    for &(b, _) in pair {
                        assert_eq!(2 * b.old_marker + b.polarity, j);
                    }
                }
            }
        }
    }
    #[test]
    fn expiration_and_proposal_are_physical() {
        for m in 0..2 {
            let mut h = Mind::default();
            for i in 0..=12 {
                assert_eq!(
                    exposure(View::Physical, &h, m),
                    if (1..=11).contains(&i) { 8 } else { 0 }
                );
                assert_eq!(exposure(View::Intervention, &h, m), 0);
                assert_eq!(
                    exposure(View::Physical, &h, 1 - m),
                    if i >= 2 { 8 } else { 0 }
                );
                assert_eq!(
                    Kind::Actual.read(&h.errors, 0, 0, 0),
                    if i == 12 { (1, 2) } else { (1, 0) }
                );
                push(&mut h.errors, -2, false, 0);
                h.errors.recent[i % 12] += if i == 0 {
                    m as f64 * 256.
                } else {
                    (1 - m) as f64 * 256.
                };
            }
            push(&mut h.errors, -6, true, 0);
            assert_eq!(exposure(View::Intervention, &h, m), 8);
            assert_eq!(exposure(View::Physical, &h, 1), if m == 0 { 8 } else { 0 });
        }
        for delta in -18..=10 {
            for r in [true, false] {
                for y in [-12, 0, 12] {
                    assert_eq!(unpack(pack(delta, r, y) + 256.), (delta, r, y as i32));
                }
            }
        }
    }
    #[test]
    fn bridges_and_fatal_attempts() {
        let sink = &mut io::sink();
        let mut w = World::new(block(990011, 2), false, sink).unwrap();
        w.boundary = 1;
        let mut tab = Table::new(Input::Full);
        let mut other = tab.clone();
        for s in 0..STATES {
            assert_eq!(tab.action(s), 0);
        }
        let a = simulate(&w, 3, "A", Mode::Train(&mut tab), PAIR, None, None, sink).unwrap();
        let b = simulate_logged(
            &w,
            3,
            "A",
            Mode::Train(&mut other),
            PAIR,
            None,
            None,
            sink,
            Some(&mut Recorder::new("A", false, true, 3)),
        )
        .unwrap();
        assert_eq!((a.slots, tab.q, tab.n), (b.slots, other.q, other.n));
        for name in ["A", "G", "H"] {
            let zero = Table::new(Input::Full);
            let q = if name == "A" { &tab } else { &zero };
            let old = if name == "A" {
                simulate(
                    &w,
                    3,
                    name,
                    Mode::Frozen(q, &mut [0; STATES]),
                    PAIR,
                    None,
                    None,
                    sink,
                )
                .unwrap()
            } else {
                super::super::super::super::play(&w, 3, "G", Mode::Greedy, sink).unwrap()
            };
            let mut rec = Recorder::new(name, true, false, 3);
            let main = simulate_logged(
                &w,
                3,
                name,
                Mode::Frozen(q, &mut [0; STATES]),
                PAIR,
                None,
                None,
                sink,
                Some(&mut rec),
            )
            .unwrap();
            assert_eq!(
                (old.slots, old.area, old.checkpoints),
                (main.slots, main.area, main.checkpoints)
            );
            let mut x = rec.prefix.x.unwrap();
            assert_eq!(x.h.errors.count, 0);
            assert_eq!(
                choice(&w, &x.h),
                assay(&w, &w.pre, w.convention(3, 0)).new as i32
            );
            let saved = x.h.clone();
            x.energy = 2;
            let mut z = Recorder::new("H", false, false, 3);
            let dead = simulate_logged(
                &w,
                3,
                "HH",
                Mode::Resume(q),
                PAIR,
                None,
                Some(&x),
                sink,
                Some(&mut z),
            )
            .unwrap();
            assert_eq!((dead.bouts, dead.death, z.future.new), (1, 1, None));
            equal_minds(&saved, z.end.as_ref().unwrap());
            let e = rec.prefix.events[0];
            let mut end = x.clone();
            end.h = rec.end.unwrap();
            let removed = omit(&end, e);
            assert_eq!(removed.h.visits, end.h.visits);
            assert_eq!(removed.h.errors.recent, end.h.errors.recent);
        }
    }
    #[test]
    fn complete_off_sample_pairs() {
        let dir = std::env::temp_dir().join(format!("probe17-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let mut out = Archive::new(&dir, 0).unwrap();
        let mut stats = writer(&dir, 0, "stats", "test").unwrap();
        let mut models = Models {
            zero: Table::new(Input::Full),
            mid: [Input::Full; 3].map(Table::new),
            q: [Input::Full; 3].map(Table::new),
            occ: [[0; STATES]; 4],
        };
        for s in 0..STATES {
            models.q[0].q[s][1] = f64::from(((s / 9) % 2 == 0) as u8);
        }
        for b in [1, 13, 29, 256] {
            let mut worlds = vec![];
            for r in [990021, 990022] {
                let mut w = World::new(block(r, 3), true, &mut out.core.trace).unwrap();
                w.boundary = b;
                let pre = assay(&w, &w.pre, w.convention(0, 0));
                let acq = acquisition(&w);
                worlds.push((w, pre, acq));
            }
            for k in 0..4 {
                run_pair(&worlds, k, &mut models, &mut out, &mut stats).unwrap();
            }
        }
        out.flush().unwrap();
        let copies = fs::read_to_string(dir.join("000-copies.csv")).unwrap();
        assert!(copies.contains(",minus,"));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn invisible_outcome_and_assay_immutability() {
        let sink = &mut io::sink();
        let mut w = World::new(block(990027, 1), false, sink).unwrap();
        w.boundary = 1;
        let saved = w.pre.clone();
        let score = choice(&w, &w.pre);
        let q = Table::new(Input::Full);
        let first = |w: &World| {
            let mut log = Recorder::new("H", true, false, 1);
            simulate_logged(
                w,
                1,
                "H",
                Mode::Frozen(&q, &mut [0; STATES]),
                PAIR,
                None,
                None,
                &mut io::sink(),
                Some(&mut log),
            )
            .unwrap();
            let x = log.prefix.x.unwrap();
            assert_eq!(x.h.errors.count, 0);
            let e = log.future.events[0];
            assert_eq!(e.a, e.proposal);
            (x.s, e.proposal, e.a)
        };
        let original = first(&w);
        for s in &mut w.bank {
            for site in &mut s.sites {
                site.food = !site.food;
                site.flip ^= 1;
            }
        }
        for site in &mut w.draws[0].scene.sites {
            site.food = !site.food;
            site.flip ^= 1;
        }
        assert_eq!(original, first(&w));
        assert_eq!(choice(&w, &w.pre), score);
        equal_minds(&saved, &w.pre);
    }
}
