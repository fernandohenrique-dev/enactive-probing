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
