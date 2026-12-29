//! Stage 21. Only the evaluator knows when physical alternative feedback first arrived.
use super::*;
const LABELS: [&str; 4] = ["EE", "UE", "EU", "UU"];
const BASE: u64 = 40_000_000;
const VALIDATION: u64 = 50_000_000;
const CHECKS: [usize; 5] = [0, 12, 36, 48, 256];

fn permitted(arm: usize, first: Option<usize>, off: usize) -> bool {
    let continued = first.is_some_and(|t| t < off);
    off >= 48 || OFFERS[0].contains(&off) || arm & (1 << usize::from(continued)) != 0
}
fn offset(t: Option<usize>) -> i32 {
    t.map_or(-1, |v| v as i32)
}

struct Output {
    life: Writer,
    positions: Writer,
    assays: Writer,
    checks: Writer,
    trace: Writer,
    visits: Writer,
}
impl Output {
    fn open(dir: &Path, i: usize) -> io::Result<Self> {
        Ok(Self {
            life: writer(
                dir,
                i,
                "life",
                "id,root,old,polarity,boundary,resource,history,controller,world,arm,entry_energy,entry_tokens,entry_bouts,bouts,energy,tokens,death,base,fee,settlement,observations,shortfall,switch48,first,trigger_energy,trigger_tokens,trigger_energy_before,trigger_tokens_before,trigger_event",
            )?,
            positions: writer(dir, i, "positions", "id,events_48")?,
            assays: writer(
                dir,
                i,
                "assays",
                "id,checkpoint,preference,energy,tokens,ordinary_new,redirect_new",
            )?,
            checks: writer(
                dir,
                i,
                "checks",
                "id_EE,initial_rule,first,first_divergence,equal_bouts,zero_tokens_at_contact,full_identity",
            )?,
            trace: writer(
                dir,
                i,
                "trace",
                "root,context,arm,t,state,before,after,proposed,proposed_command,marker,command,pulse,payout,stay,left,tie0,tie1,food0,shadow0,flip0,food1,shadow1,flip1",
            )?,
            visits: writer(dir, i, "visits", "id,alternative_mask,redirect_mask")?,
        })
    }
    fn finish(mut self) -> io::Result<()> {
        for file in [
            &mut self.life,
            &mut self.positions,
            &mut self.assays,
            &mut self.checks,
            &mut self.trace,
            &mut self.visits,
        ] {
            file.flush()?;
        }
        Ok(())
    }
}
#[derive(Clone)]
struct Branch {
    state: State,
    cost: Ledger,
    first: Option<usize>,
    trigger: [i32; 5],
    events: [u16; 48],
    masks: [[u64; 64]; 2],
    visits: [usize; 2],
    bank: [i32; 6],
}
impl Branch {
    fn new(start: &(State, Ledger)) -> Self {
        Self {
            state: start.0.clone(),
            cost: start.1.clone(),
            first: None,
            trigger: [-1; 5],
            events: [0; 48],
            masks: [[0; 64]; 2],
            visits: [0; 2],
            bank: [-1; 6],
        }
    }
    fn same(&self, other: &Self) {
        let (a, b) = (&self.state, &other.state);
        assert_eq!(
            (a.energy, a.tokens, a.bouts, a.death),
            (b.energy, b.tokens, b.bouts, b.death)
        );
        equal_minds(&a.mind, &b.mind);
        assert_eq!(self.first, other.first);
        assert_eq!(self.visits, other.visits);
    }
    fn record_contact(
        &mut self,
        t: usize,
        a: Action,
        new: usize,
        obs: Obs,
        before: i32,
        tokens: usize,
    ) {
        if self.first.is_none() && t < 48 && a.0 == new && obs.is_some() {
            self.first = Some(t);
            self.trigger = [
                self.state.energy,
                self.state.tokens as i32,
                before,
                tokens as i32,
                self.events[t] as i32,
            ];
        }
    }
}
#[derive(Debug, PartialEq, Clone, Copy)]
struct Step {
    row: usize,
    bit: usize,
    raw: i8,
    gap: u64,
    support: [u32; 2],
    proposal: Action,
    request: usize,
    executed: Action,
    obs: Obs,
    redirect: usize,
}
struct Trial<'a> {
    w: &'a World,
    k: usize,
    c: usize,
    q: &'a Models18,
    tags: [String; 4],
}
impl Trial<'_> {
    // Shared immutable indexed draws mean equal absolute clocks address the exact same scene.
    fn advance(
        &self,
        branch: &mut Branch,
        arm: usize,
        t: usize,
        trace: &mut Writer,
    ) -> io::Result<Option<Step>> {
        let allow = permitted(arm, branch.first, t);
        if t < 48 {
            branch.events[t] = u16::from(allow) << 1;
        }
        let s = &mut branch.state;
        if s.energy == 0 {
            return Ok(None);
        }
        let w = self.w;
        let d = w.draws[w.boundary + t - 1];
        assert_eq!(s.bouts + 1, w.boundary + t);
        let p = s.mind.evidence.choose(d.scene.ties);
        let fee = price(self.k);
        let l = lookup(s, p, fee, reader(self.c, 0, 0), self.q, None);
        let redirect = usize::from(allow) * l.action;
        let before = s.energy;
        let tokens = s.tokens;
        let (a, obs) = s.step(w, self.k, p, redirect);
        branch
            .cost
            .advance(s, before, fee * redirect as i32, a, obs);
        if a.0 == w.b.new_marker() && obs.is_some() {
            branch.visits[redirect] += 1;
            branch.masks[redirect][t / 64] |= 1 << (t % 64);
        }
        if w.sample {
            write_trace(
                trace,
                w.b.root,
                self.k,
                &self.tags[arm],
                s.bouts,
                d.scene,
                l.row,
                p,
                a,
                obs,
                before,
                s.energy,
            )?;
        }
        if t < 48 {
            let mut event = 1 | (l.action << 2) | (p.0 << 3) | (p.1 << 4) | (a.0 << 5) | (a.1 << 6);
            if let Some((pulse, pay, stay)) = obs {
                event |= 128
                    | (pulse << 8)
                    | (usize::from(pay > 0) << 9)
                    | (usize::from(stay) << 10)
                    | (usize::from(s.death == 2) << 11);
            }
            branch.events[t] |= event as u16;
            branch.record_contact(t, a, w.b.new_marker(), obs, before, tokens);
        }
        Ok(Some(Step {
            row: l.row,
            bit: l.bit,
            raw: l.raw,
            gap: l.gap.to_bits(),
            support: l.n,
            proposal: p,
            request: l.action,
            executed: a,
            obs,
            redirect,
        }))
    }
}
fn compare(
    a: &Branch,
    b: &Branch,
    events: [Option<Step>; 2],
    t: usize,
    diverged: &mut Option<usize>,
) {
    if diverged.is_some() {
        return;
    }
    let [left, right] = events;
    assert_eq!(left.is_some(), right.is_some());
    if let (Some(l), Some(r)) = (left, right)
        && l.redirect != r.redirect
    {
        assert!(t < 48 && a.first.is_some_and(|u| u < t) && a.first == b.first);
        assert!(a.trigger[1] > 0 && a.trigger[0] > 0);
        assert!(l.request == 1 && r.request == 1 && l.proposal == r.proposal && l.row == r.row);
        assert_eq!((l.redirect, r.redirect), (0, 1));
        assert!(!OFFERS[0].contains(&t));
        *diverged = Some(t);
        return;
    }
    assert_eq!(left, right);
    a.same(b);
    if t < 48 && a.first.is_none_or(|u| t <= u) {
        assert_eq!(a.events[t], b.events[t]);
    }
}
fn check_guards(b: &[Branch; 4], diff: [Option<usize>; 2]) {
    for j in 0..2 {
        assert_eq!(b[j].first, b[j + 2].first);
        assert_eq!(b[j].trigger, b[j + 2].trigger);
        if b[j].first.is_none_or(|t| t == 47) || b[j].trigger[0] == 0 || b[j].trigger[1] == 0 {
            assert!(diff[j].is_none());
        }
        if diff[j].is_none() {
            b[j].same(&b[j + 2]);
            assert_eq!(b[j].bank, b[j + 2].bank);
        }
    }
}
fn write_mask(f: &mut Writer, mask: &[u64; 64]) -> io::Result<()> {
    write!(f, ",")?;
    if let Some(last) = mask.iter().rposition(|&word| word != 0) {
        for word in &mask[..=last] {
            write!(f, "{word:016x}")?;
        }
    }
    Ok(())
}
fn save(
    out: &mut Output,
    id: usize,
    x: usize,
    start: &State,
    trial: &Trial,
    branches: &[Branch; 4],
    diff: [Option<usize>; 2],
) -> io::Result<()> {
    let w = trial.w;
    for j in 0..2 {
        let z = &branches[j];
        let equal = diff[j].unwrap_or(z.state.bouts - start.bouts);
        writeln!(
            out.checks,
            "{id},{j},{},{},{equal},{},{}",
            offset(z.first),
            offset(diff[j]),
            u8::from(z.trigger[1] == 0),
            u8::from(diff[j].is_none())
        )?;
    }
    for (arm, z) in branches.iter().enumerate() {
        let idx = id + arm;
        let (s, h) = (&z.state, &z.cost);
        let switched = (0..16).contains(&z.bank[0]) && z.first.is_some() && z.bank[3] > 16;
        writeln!(
            out.life,
            "{idx},{},{},{},{},{},{x},{},{},{arm},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            w.b.root,
            w.b.old_marker,
            w.b.polarity,
            w.boundary,
            trial.k % 4,
            trial.c,
            trial.k / 4,
            start.energy,
            start.tokens,
            start.bouts,
            s.bouts,
            s.energy,
            s.tokens,
            s.death,
            h.base,
            h.fee,
            h.settle,
            h.feedback,
            h.fatal_shortfall,
            u8::from(switched),
            offset(z.first),
            z.trigger[0],
            z.trigger[1],
            z.trigger[2],
            z.trigger[3],
            z.trigger[4]
        )?;
        write!(out.positions, "{idx},")?;
        for event in z.events {
            write!(out.positions, "{event:03x}")?;
        }
        writeln!(out.positions)?;
        write!(out.visits, "{idx}")?;
        for mask in &z.masks {
            write_mask(&mut out.visits, mask)?;
        }
        writeln!(out.visits)?;
    }
    Ok(())
}
fn quartet(
    trial: &Trial,
    start: &(State, Ledger),
    x: usize,
    id: usize,
    out: &mut Output,
    order: [usize; 4],
) -> io::Result<()> {
    let w = trial.w;
    let mut branches = std::array::from_fn::<_, 4, _>(|_| Branch::new(start));
    let mut diff = [None; 2];
    let mut t = 0;
    for (cp, end) in CHECKS.into_iter().chain([H + 1 - w.boundary]).enumerate() {
        while t < end {
            if t >= 48 && branches.iter().all(|z| z.state.energy == 0) {
                t = end;
                break;
            }
            let mut events = [None; 4];
            for arm in order {
                events[arm] = trial.advance(&mut branches[arm], arm, t, &mut out.trace)?;
            }
            for j in 0..2 {
                compare(
                    &branches[j],
                    &branches[j + 2],
                    [events[j], events[j + 2]],
                    t,
                    &mut diff[j],
                );
            }
            if t == 0 || branches[0].first == Some(0) {
                for j in [0, 2] {
                    assert_eq!(events[j], events[j + 1]);
                    branches[j].same(&branches[j + 1]);
                }
            }
            t += 1;
        }
        for (arm, z) in branches.iter_mut().enumerate() {
            let s = &z.state;
            z.bank[cp] = assay(w, s);
            writeln!(
                out.assays,
                "{},{cp},{},{},{},{},{}",
                id + arm,
                z.bank[cp],
                s.energy,
                s.tokens,
                z.visits[0],
                z.visits[1]
            )?;
        }
        check_guards(&branches, diff);
        if branches[0].first == Some(0) {
            for j in [0, 2] {
                assert_eq!(branches[j].bank, branches[j + 1].bank);
            }
        }
    }
    save(out, id, x, &start.0, trial, &branches, diff)
}
fn panel21(raw: &Path, dir: &Path, i: usize, base: u64) -> io::Result<()> {
    let q = replay::tables(raw, i)?;
    let mut out = Output::open(dir, i)?;
    let mut sampled = [false; 2];
    let mut cells = [0; 4];
    let mut id = 0;
    for (j, cell) in schedule(i, base + 4_000_000, 4).into_iter().enumerate() {
        cells[cell] += 1;
        let b = block(base + (256 * i + j) as u64, cell);
        let w = World::new(b, !sampled[b.old_marker], &mut out.trace)?;
        sampled[b.old_marker] = true;
        for k in 0..4 {
            for x in 0..2 {
                let start = prefix20(&w, k, x, &q, &mut out.trace)?;
                for c in 0..2 {
                    for context in [k, k + 4] {
                        let trial = Trial {
                            w: &w,
                            k: context,
                            c,
                            q: &q,
                            tags: LABELS.map(|arm| format!("{x}-{c}-{arm}")),
                        };
                        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            quartet(&trial, &start, x, id, &mut out, [0, 1, 2, 3])
                        }));
                        match result {
                            Ok(r) => r?,
                            Err(e) => {
                                eprintln!(
                                    "trajectory mismatch panel={i} id={id} root={} context={context} builder={x} controller={c}",
                                    b.root
                                );
                                std::panic::resume_unwind(e);
                            }
                        }
                        id += 4;
                    }
                }
            }
        }
    }
    assert_eq!(cells, [64; 4]);
    assert_eq!(id, 32768);
    out.finish()
}
pub fn run(mode: &str, raw: &Path, dir: &Path) -> io::Result<()> {
    let (n, base) = match mode {
        "--benchmark" => (1, VALIDATION),
        "--collect" => (128, BASE),
        _ => return Err(io::Error::other("expected --benchmark or --collect")),
    };
    fs::create_dir(dir)?;
    std::thread::scope(|scope| {
        let jobs: Vec<_> = (0..6.min(n))
            .map(|lane| {
                scope.spawn(move || -> io::Result<()> {
                    for i in (lane..n).step_by(6) {
                        panel21(raw, dir, i, base)?;
                        eprintln!("completed panel {i}");
                    }
                    Ok(())
                })
            })
            .collect();
        for job in jobs {
            job.join().unwrap()?;
        }
        Ok(())
    })
}
#[cfg(test)]
mod tests;
