//! Stage 20: externally timed permission for the existing frozen redirect.
use super::*;
pub mod contact;
pub mod gaps;

const OFFERS: [[usize; 5]; 3] = [[0, 9, 18, 27, 36], [0, 6, 18, 30, 36], [0, 12, 18, 24, 36]];
const UNION: [usize; 9] = [0, 6, 9, 12, 18, 24, 27, 30, 36];
const PROSPECTIVE: u64 = 20_000_000;
const BENCH: u64 = 30_000_000;

fn offered(schedule: usize, off: usize) -> bool {
    schedule == 3 || off >= 48 || OFFERS[schedule].contains(&off)
}
fn assay(w: &World, s: &State) -> i32 {
    if s.energy == 0 {
        -1
    } else {
        choice(w, &s.mind)
    }
}

/// Costs are actual clipped debits; settlement is the realized change after debit.
#[derive(Default, Clone)]
struct Ledger {
    fatal_shortfall: i32,
    base: i32,
    fee: i32,
    settle: i32,
    attempts: usize,
    feedback: usize,
    last_rank: [usize; 2],
}
impl Ledger {
    fn advance(&mut self, s: &State, before: i32, fee: i32, a: Action, obs: Obs) {
        self.attempts += 1;
        let base = before.min(2);
        let surcharge = (before - base).min(fee);
        self.fatal_shortfall += fee + 2 - base - surcharge;
        self.base += base;
        self.fee += surcharge;
        self.settle += s.energy - (before - base - surcharge);
        if obs.is_some() {
            self.feedback += 1;
            self.last_rank[a.0] = self.feedback;
        }
    }
}
struct Streams20 {
    trace: Writer,
    offers: Writer,
    life: Writer,
    visits: Writer,
    assays: Writer,
    outcomes: Writer,
}
impl Streams20 {
    fn new(dir: &Path, i: usize) -> io::Result<Self> {
        Ok(Self {
            trace: writer(
                dir,
                i,
                "trace",
                "root,context,arm,t,state,before,after,proposed,proposed_command,marker,command,pulse,payout,stay,left,tie0,tie1,food0,shadow0,flip0,food1,shadow1,flip1",
            )?,
            offers: writer(
                dir,
                i,
                "offers",
                "id,offset,status,reserve,tokens,proposal,command,marker,executed_command,observation,row,exposure,return_code,reason,cumulative_alt,cumulative_new,rank,previous_pre_rank,previous_observed_rank,previous_marker,alternative_rank,new_rank",
            )?,
            life: writer(
                dir,
                i,
                "life",
                "id,root,old,polarity,boundary,resource,history,controller,schedule,world,start_energy,start_tokens,start_bouts,bouts,end_energy,tokens,death,base,surcharge,settlement,observations,blocked,window_redirects,window_base,window_surcharge,window_settlement,window_ordinary_feedback,window_redirect_feedback,debit_shortfall",
            )?,
            visits: writer(
                dir,
                i,
                "visits",
                "id,first_new,last_new,new_ordinary,new_redirected,gap_count,gap_sum,gap_min,gap_max,window_new_ordinary,window_new_redirected,window_nonoffer_ordinary_new,window_empty_attempts",
            )?,
            assays: writer(
                dir,
                i,
                "assays",
                "id,checkpoint,preference,reserve,tokens,ordinary_new,redirected_new",
            )?,
            outcomes: writer(
                dir,
                i,
                "outcomes",
                "id,switch48,alive48,lifetime,signed_pair",
            )?,
        })
    }
    fn flush(&mut self) -> io::Result<()> {
        for f in [
            &mut self.trace,
            &mut self.offers,
            &mut self.life,
            &mut self.visits,
            &mut self.assays,
            &mut self.outcomes,
        ] {
            f.flush()?;
        }
        Ok(())
    }
}
fn prefix20(
    w: &World,
    k: usize,
    x: usize,
    q: &Models18,
    trace: &mut Writer,
) -> io::Result<(State, Ledger)> {
    let mut s = State::initial(w, k);
    let mut ledger = Ledger::default();
    for t in 1..w.boundary {
        if s.energy == 0 {
            break;
        }
        let d = w.draws[t - 1];
        let p = s.mind.evidence.choose(d.scene.ties);
        let l = lookup(&s, p, price(k), reader(x, 0, 0), q, None);
        let before = s.energy;
        let (a, obs) = s.step(w, k, p, l.action);
        ledger.advance(&s, before, price(k) * l.action as i32, a, obs);
        if w.sample {
            write_trace(
                trace,
                w.b.root,
                k,
                ["prefixA", "prefixH"][x],
                t,
                d.scene,
                l.row,
                p,
                a,
                obs,
                before,
                s.energy,
            )?;
        }
    }
    Ok((s, ledger))
}
#[derive(Clone, Copy, Default)]
struct Outcome {
    switched: bool,
    pref: i32,
    bouts: usize,
}
#[allow(clippy::too_many_arguments)]
fn follow(
    w: &World,
    k: usize,
    x: usize,
    c: usize,
    arm: usize,
    id: usize,
    q: &Models18,
    start: &(State, Ledger),
    out: &mut Streams20,
) -> io::Result<Outcome> {
    let (mut s, mut costs) = start.clone();
    let b = w.boundary;
    let initial = assay(w, &s);
    let new = w.b.new_marker();
    let mut visits = [0usize; 2];
    let (mut first, mut last, mut mingap, mut maxgap) = (0, 0, usize::MAX, 0);
    let mut previous = (-1i32, -1i32, -1i32);
    let (mut blocked, mut wr, mut ordinary_nonoffer, mut empty) = (0, 0, 0, 0);
    let mut wobs = [0; 2];
    let mut outcome = Outcome::default();
    let mut window = (0, 0, 0, [0; 2]);
    let tag = format!("{x}-{c}-{arm}");
    let mut t = b;
    for (cp, end) in [b, b + 12, b + 36, b + 48, b + 256, H + 1]
        .into_iter()
        .enumerate()
    {
        while t < end {
            let off = t - b;
            let allow = offered(arm, off);
            let log_slot = off < 48
                && if arm == 3 {
                    UNION.contains(&off)
                } else {
                    allow
                };
            if s.energy == 0 {
                if log_slot {
                    writeln!(
                        out.offers,
                        "{id},{off},0,0,{},-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1",
                        s.tokens
                    )?;
                }
                if off >= 36 {
                    t = end
                } else {
                    t += 1
                }
                continue;
            }
            let d = w.draws[t - 1];
            let p = s.mind.evidence.choose(d.scene.ties);
            let l = lookup(&s, p, price(k), reader(c, 0, 0), q, None);
            let redirect = usize::from(allow) * l.action;
            blocked += l.action - redirect;
            let before = s.energy;
            let tokens = s.tokens;
            let diag = if log_slot {
                let alt = p.0 ^ 1;
                Some((
                    Kind::Actual.read(&s.mind.errors, price(k), 0, 0),
                    s.mind.visits[alt],
                    s.mind.visits[new],
                    costs.feedback,
                    costs.last_rank[alt],
                    costs.last_rank[new],
                ))
            } else {
                None
            };
            let (a, obs) = s.step(w, k, p, redirect);
            costs.advance(&s, before, price(k) * redirect as i32, a, obs);
            if off < 48 {
                wr += redirect;
                empty += usize::from(tokens == 0);
                wobs[redirect] += usize::from(obs.is_some());
            }
            if obs.is_some() && a.0 == new {
                visits[redirect] += 1;
                if first == 0 {
                    first = t;
                } else {
                    mingap = mingap.min(t - last);
                    maxgap = maxgap.max(t - last);
                }
                last = t;
                ordinary_nonoffer += usize::from(off < 48 && !allow && redirect == 0);
            }
            if let Some(((code, reason), alt_vis, new_vis, rank, alt_rank, new_rank)) = diag {
                let status = if tokens == 0 { 1 } else { 2 + redirect };
                // Observation: 0 fatal debit, 1 observed/fatal settlement, 2 observed/live.
                let observed = if obs.is_none() {
                    0
                } else if s.energy == 0 {
                    1
                } else {
                    2
                };
                writeln!(
                    out.offers,
                    "{id},{off},{status},{before},{tokens},{},{},{},{},{observed},{},{},{code},{reason},{alt_vis},{new_vis},{rank},{},{},{},{alt_rank},{new_rank}",
                    p.0, p.1, a.0, a.1, l.row, l.bit, previous.0, previous.1, previous.2
                )?;
                previous = (
                    rank as i32,
                    if obs.is_some() {
                        costs.feedback as i32
                    } else {
                        -1
                    },
                    a.0 as i32,
                );
            }
            if w.sample {
                write_trace(
                    &mut out.trace,
                    w.b.root,
                    k,
                    &tag,
                    t,
                    d.scene,
                    l.row,
                    p,
                    a,
                    obs,
                    before,
                    s.energy,
                )?;
            }
            t += 1;
        }
        let pref = if cp == 0 { initial } else { assay(w, &s) };
        writeln!(
            out.assays,
            "{id},{cp},{pref},{},{},{},{}",
            s.energy, s.tokens, visits[0], visits[1]
        )?;
        if cp == 3 {
            window = (
                costs.base - start.1.base,
                costs.fee - start.1.fee,
                costs.settle - start.1.settle,
                visits,
            );
            outcome.pref = pref;
            outcome.switched = (0..16).contains(&initial) && first > 0 && pref > 16;
        }
    }
    let count = visits.iter().sum::<usize>().saturating_sub(1);
    writeln!(
        out.visits,
        "{id},{first},{last},{},{},{count},{},{},{maxgap},{},{},{ordinary_nonoffer},{empty}",
        visits[0],
        visits[1],
        last - first,
        if count == 0 { 0 } else { mingap },
        window.3[0],
        window.3[1]
    )?;
    writeln!(
        out.life,
        "{id},{},{},{},{b},{},{x},{c},{arm},{},{},{},{},{},{},{},{},{},{},{},{},{blocked},{wr},{},{},{},{},{},{}",
        w.b.root,
        w.b.old_marker,
        w.b.polarity,
        k % 4,
        k / 4,
        start.0.energy,
        start.0.tokens,
        start.0.bouts,
        s.bouts,
        s.energy,
        s.tokens,
        s.death,
        costs.base,
        costs.fee,
        costs.settle,
        costs.feedback,
        window.0,
        window.1,
        window.2,
        wobs[0],
        wobs[1],
        costs.fatal_shortfall
    )?;
    outcome.bouts = s.bouts;
    Ok(outcome)
}
fn panel(dir: &Path, raw: &Path, i: usize, base: u64) -> io::Result<()> {
    let q = replay::tables(raw, i)?;
    let mut out = Streams20::new(dir, i)?;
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
                    for arm in 0..4 {
                        let r = follow(&w, k, x, c, arm, id, &q, &start, &mut out)?;
                        let s = follow(&w, k + 4, x, c, arm, id + 1, &q, &start, &mut out)?;
                        let signed = i32::from(r.switched && (0..16).contains(&s.pref))
                            - i32::from(s.switched && (0..16).contains(&r.pref));
                        for a in [r, s] {
                            writeln!(
                                out.outcomes,
                                "{id},{},{},{},{signed}",
                                u8::from(a.switched),
                                u8::from(a.pref >= 0),
                                a.bouts
                            )?;
                            id += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(cells, [64; 4]);
    assert_eq!(id, 32768);
    out.flush()
}
pub fn run(mode: &str, raw: &Path, dir: &Path) -> io::Result<()> {
    let (n, base) = match mode {
        "--benchmark" => (1, BENCH),
        "--collect" => (128, PROSPECTIVE),
        _ => return Err(io::Error::other("expected --benchmark or --collect")),
    };
    fs::create_dir(dir)?;
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..6.min(n))
            .map(|lane| {
                scope.spawn(move || -> io::Result<()> {
                    for i in (lane..n).step_by(6) {
                        panel(dir, raw, i, base)?;
                        eprintln!("verified allocation and collected panel {i}");
                    }
                    Ok(())
                })
            })
            .collect();
        for h in handles {
            h.join().expect("panel worker")?;
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests;
