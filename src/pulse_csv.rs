use embodied_mind_rust::probing::discovery::{
    Block, Phase,
    revisit::{
        Event,
        pulse::{self, Case, Recorder, Snapshot},
    },
};
use std::io::{self, Write};

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Summary,
    Online,
    Matched,
}

struct Export<'a, W> {
    out: &'a mut W,
    block: Block,
    mode: Mode,
    result: io::Result<()>,
}

fn header(out: &mut impl Write, mode: Mode) -> io::Result<()> {
    match mode {
        Mode::Online => {
            write!(out, "proposal,proposal_command,trigger,prediction,")?;
            super::discovery_csv::write_header(out, &super::discovery_csv::Output::Trace(None))
        }
        Mode::Matched => {
            write!(
                out,
                "root,old,polarity,phase,time,marker,scene,position,food,command,pulse,flip,shadow"
            )?;
            for name in pulse::READS {
                write!(out, ",stay_{name}")?;
            }
            writeln!(out)
        }
        Mode::Summary => {
            write!(out, "root,old,polarity,branch,time,marker,changed")?;
            for arm in pulse::ARMS {
                for cmd in 0..2 {
                    for pulse in 0..2 {
                        for bait in ["trap", "food"] {
                            write!(out, ",{arm}_c{cmd}_p{pulse}_{bait}")?;
                        }
                    }
                }
                for field in ["new", "food", "stay", "leave", "energy"] {
                    write!(out, ",{arm}_free_{field}")?;
                }
            }
            for read in pulse::READS {
                for field in [
                    "stay0",
                    "stay1",
                    "leave0",
                    "leave1",
                    "different",
                    "same_correct",
                    "fixed_correct",
                ] {
                    write!(out, ",{read}_{field}")?;
                }
            }
            writeln!(out)
        }
    }
}

impl<W: Write> Recorder for Export<'_, W> {
    fn online(&mut self, phase: Phase, bout: usize, event: &Event) {
        if self.mode != Mode::Online || self.result.is_err() {
            return;
        }
        self.result = write!(
            self.out,
            "{},{},{:?},{},",
            event.proposal.0, event.proposal.1, event.trigger, event.prediction
        )
        .and_then(|_| {
            super::discovery_csv::write_trace(self.out, self.block, phase, bout, event.probe)
        });
    }
    fn matched(&mut self, c: Case) {
        if self.mode != Mode::Matched || self.result.is_err() {
            return;
        }
        let b = self.block;
        self.result = (|| {
            write!(
                self.out,
                "{},{},{},{},{},{},{},{},{},{},{},{},{}",
                b.root,
                b.old_marker,
                b.polarity,
                c.phase.id(),
                c.time,
                c.marker,
                c.scene,
                c.position,
                u8::from(c.food),
                c.command,
                c.pulse,
                c.flip,
                c.shadow
            )?;
            for stay in c.stayed {
                write!(self.out, ",{}", u8::from(stay))?;
            }
            writeln!(self.out)
        })();
    }
    fn snapshot(&mut self, row: Snapshot) {
        if self.mode != Mode::Summary || self.result.is_err() {
            return;
        }
        let b = self.block;
        self.result = (|| {
            let branch = match row.phase {
                Phase::Acquisition => 0,
                Phase::Reversal => 1,
                Phase::Sham => 2,
            };
            write!(
                self.out,
                "{},{},{},{branch},{},{},{}",
                b.root, b.old_marker, b.polarity, row.time, row.marker, row.changed
            )?;
            for (counts, free) in row.counts.into_iter().zip(row.free) {
                for count in counts.into_iter().flatten().flatten() {
                    write!(self.out, ",{count}")?;
                }
                write!(
                    self.out,
                    ",{},{},{},{},{}",
                    free.new_choices,
                    free.food,
                    free.stayed_with_food,
                    free.left_trap,
                    free.net_energy
                )?;
            }
            for s in row.scores {
                write!(
                    self.out,
                    ",{},{},{},{},{},{},{}",
                    s.stay[0],
                    s.stay[1],
                    s.leave[0],
                    s.leave[1],
                    s.different,
                    s.same_correct,
                    s.fixed_correct
                )?;
            }
            writeln!(self.out)
        })();
    }
}

pub fn write(out: &mut impl Write, mode: Mode, root: Option<u64>) -> io::Result<()> {
    header(out, mode)?;
    let mut sampled = [0; 2];
    for block in pulse::blocks() {
        if mode != Mode::Summary
            && !root.map_or(sampled[block.old_marker] < 32, |r| r == block.root)
        {
            continue;
        }
        sampled[block.old_marker] += 1;
        let mut export = Export {
            out,
            block,
            mode,
            result: Ok(()),
        };
        pulse::run(block, &mut export);
        export.result?;
    }
    out.flush()
}

// Stage 13 reuses the full Stage 12 schema. Attach a schedule ledger to the
// final old-marker row of each continuation so it is stored exactly once.
#[derive(Default)]
struct Ledger {
    acquisition: [[usize; 2]; 2],
    visits: [[usize; 2]; 2],
    changes: [usize; 4],
    sites: [usize; 2],
    ties: usize,
    slots: String,
    energy: i32,
    food: usize,
    stay: usize,
    leave: usize,
}

impl Ledger {
    fn observe(&mut self, phase: Phase, bout: usize, e: &Event, policy: &str) {
        use embodied_mind_rust::probing::discovery::revisit::Trigger;
        use std::fmt::Write;
        let p = e.probe;
        let (m, c) = (p.marker(), p.command);
        if phase == Phase::Acquisition {
            self.acquisition[m][c] += 1;
            return;
        }
        if bout == 1 {
            *self = Self {
                acquisition: self.acquisition,
                visits: self.acquisition,
                ..Self::default()
            };
        }
        if e.trigger != Trigger::Ordinary {
            let [a, b] = self.visits[m];
            assert_eq!(self.sites.iter().sum::<usize>(), (bout - 1) / 64);
            if policy == "C" && a != b {
                assert_eq!(c, usize::from(a > b));
            }
            if policy == "R" {
                assert_ne!(m, e.proposal.0);
            }
            self.ties += usize::from(a == b);
            self.sites[m] += 1;
            self.changes[(m ^ e.proposal.0) + 2 * (c ^ e.proposal.1)] += 1;
            write!(
                self.slots,
                "{bout}.{}{}.{m}{c}.{a}.{b} ",
                e.proposal.0, e.proposal.1
            )
            .unwrap();
        } else {
            assert_eq!((m, c), e.proposal);
        }
        self.visits[m][c] += 1;
        self.energy += i32::from(p.net_energy());
        let food = p.payout() > 0;
        self.food += usize::from(food);
        self.stay += usize::from(food && p.stayed);
        self.leave += usize::from(!food && !p.stayed);
        if bout == 4096 {
            assert_eq!(self.changes.iter().sum::<usize>(), 64);
            if policy != "R" {
                assert_eq!(self.sites, [32, 32]);
            }
        }
    }
}

struct Fork<'a> {
    policy: &'static str,
    ledger: Ledger,
    export: Export<'a, Vec<u8>>,
}
impl Recorder for Fork<'_> {
    fn online(&mut self, phase: Phase, bout: usize, e: &Event) {
        self.ledger.observe(phase, bout, e, self.policy);
        if self.export.mode == Mode::Online {
            write!(self.export.out, "{},", self.policy).unwrap();
            self.export.online(phase, bout, e);
        }
    }
    fn matched(&mut self, c: Case) {
        if self.export.mode == Mode::Matched {
            write!(self.export.out, "{},", self.policy).unwrap();
            self.export.matched(c);
        }
    }
    fn snapshot(&mut self, row: Snapshot) {
        if self.export.mode != Mode::Summary {
            return;
        }
        let l = &self.ledger;
        let w = &mut self.export.out;
        write!(w, "{},", self.policy).unwrap();
        if row.time == 4096 && row.marker == self.export.block.old_marker {
            for n in l
                .changes
                .into_iter()
                .chain(l.sites)
                .chain([l.ties, l.food, l.stay, l.leave])
            {
                write!(w, "{n},").unwrap();
            }
            write!(w, "{},{},", l.energy, l.slots.trim_end()).unwrap();
        } else {
            write!(w, ",,,,,,,,,,,,").unwrap();
        }
        self.export.snapshot(row);
    }
}

pub fn coverage(out: &mut impl Write, mode: Mode, root: Option<u64>) -> io::Result<()> {
    use pulse::coverage;
    write!(out, "policy,")?;
    if mode == Mode::Summary {
        write!(
            out,
            "neither,marker_only,command_only,both,A,B,ties,food,stay_food,leave_trap,energy,slots,"
        )?;
    }
    header(out, mode)?;
    let mut sampled = [0; 2];
    for block in coverage::blocks() {
        if mode != Mode::Summary
            && !root.map_or(sampled[block.old_marker] < 32, |r| r == block.root)
        {
            continue;
        }
        sampled[block.old_marker] += 1;
        let mut buffers: [Vec<u8>; 3] = Default::default();
        let mut forks = ["R", "S", "C"]
            .into_iter()
            .zip(buffers.iter_mut())
            .map(|(policy, out)| Fork {
                policy,
                ledger: Ledger::default(),
                export: Export {
                    out,
                    block,
                    mode,
                    result: Ok(()),
                },
            })
            .collect::<Vec<_>>();
        coverage::run(block, forks.as_mut_slice().try_into().unwrap());
        for fork in forks {
            fork.export.result?;
            out.write_all(fork.export.out)?;
        }
    }
    out.flush()
}
