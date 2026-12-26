use embodied_mind_rust::probing::discovery::{
    Block, CHECKPOINTS, Phase,
    revisit::{self, ResultRow, Trigger},
};
use std::io::{self, Write};

fn summary(out: &mut impl Write, b: Block, row: ResultRow) -> io::Result<()> {
    let alarms = row
        .redirects
        .iter()
        .filter(|r| r.reason == Trigger::Alarm)
        .count();
    let deadlines = row
        .redirects
        .iter()
        .filter(|r| r.reason == Trigger::Deadline)
        .count();
    write!(
        out,
        "{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
        b.root,
        b.old_marker,
        b.polarity,
        row.policy.id(),
        row.phase.id(),
        row.first_new.unwrap_or(0),
        row.first_ordinary.unwrap_or(0),
        row.tail_new,
        row.tail_ordinary,
        row.restored,
        alarms,
        deadlines,
        row.redirects.len() - alarms - deadlines,
        row.redirects.first().map_or(0, |r| r.bout)
    )?;
    for score in row.scores {
        for a in score {
            write!(
                out,
                ",{},{},{},{},{}",
                a.new_choices, a.food, a.stayed_with_food, a.left_trap, a.net_energy
            )?;
        }
    }
    write!(out, ",")?;
    for r in row.redirects {
        write!(
            out,
            "{}:{:?}:{}:{}:{}|",
            r.bout, r.reason, r.marker, r.command, r.returns
        )?;
    }
    writeln!(out)
}

pub fn write(out: &mut impl Write, audit: bool, root: Option<u64>) -> io::Result<()> {
    if audit {
        write!(
            out,
            "policy,proposal,proposal_command,trigger,score,prediction,"
        )?;
        super::discovery_csv::write_header(out, &super::discovery_csv::Output::Trace(root))?;
    } else {
        write!(
            out,
            "root,old,polarity,policy,phase,first_new,first_ordinary,tail_new,tail_ordinary,restored,alarms,deadlines,random,first_redirect"
        )?;
        for t in CHECKPOINTS {
            for arm in ["active", "replay", "blind"] {
                for field in ["new", "food", "stay_food", "leave_trap", "energy"] {
                    write!(out, ",{arm}_{t}_{field}")?;
                }
            }
        }
        writeln!(out, ",redirects")?;
    }
    let mut traced = [0; 2];
    for block in revisit::blocks() {
        let mut result = Ok(());
        if audit {
            if !root.map_or(traced[block.old_marker] < 32, |r| r == block.root) {
                continue;
            }
            traced[block.old_marker] += 1;
            revisit::run(
                block,
                |_| {},
                |policy, phase, bout, event| {
                    if result.is_err() {
                        return;
                    }
                    let label = if phase == Phase::Acquisition {
                        "shared"
                    } else {
                        policy.id()
                    };
                    result = write!(
                        out,
                        "{label},{},{},{:?},{},{},",
                        event.proposal.0,
                        event.proposal.1,
                        event.trigger,
                        event.score.unwrap_or(-1.0),
                        event.prediction
                    )
                    .and_then(|_| {
                        super::discovery_csv::write_trace(out, block, phase, bout, event.probe)
                    });
                },
            );
        } else {
            revisit::run(
                block,
                |row| {
                    if result.is_ok() {
                        result = summary(out, block, row)
                    }
                },
                |_, _, _, _| {},
            );
        }
        result?;
    }
    out.flush()
}
