use std::io::{self, Write};

use embodied_mind_rust::probing::{
    DECISION_TICK, FIRST_PAYOUT_TICK,
    discovery::{self, Arm, Assay, Block, Phase, Probe, Snapshot},
};

pub enum Output {
    Assays,
    Diagnostics,
    Trace(Option<u64>),
}

pub fn write(out: &mut impl Write, output: Output) -> io::Result<()> {
    write_header(out, &output)?;
    let mut traced = [0; 2];
    for block in discovery::blocks() {
        match output {
            Output::Assays | Output::Diagnostics => {
                let mut result = Ok(());
                discovery::run_block(
                    block,
                    |row| {
                        if result.is_ok() {
                            result = match output {
                                Output::Assays => write_assays(out, block, row),
                                _ => write_diagnostics(out, block, row),
                            };
                        }
                    },
                    |_, _, _| {},
                );
                result?;
            }
            Output::Trace(root) => {
                let direction = block.old_marker;
                if root.map_or(traced[direction] < 32, |root| root == block.root) {
                    let mut result = Ok(());
                    discovery::run_block(
                        block,
                        |_| {},
                        |phase, bout, row| {
                            if result.is_ok() {
                                result = write_trace(out, block, phase, bout, row);
                            }
                        },
                    );
                    result?;
                    traced[direction] += 1;
                }
            }
        }
    }
    out.flush()
}

pub(super) fn write_header(out: &mut impl Write, output: &Output) -> io::Result<()> {
    write!(out, "root_seed,old_marker,new_marker,polarity,phase,bout,")?;
    match output {
        Output::Assays => writeln!(
            out,
            "arm,new_choices,new_old_left,new_old_right,new_layout_0,new_layout_1,new_layout_2,new_layout_3,food,stayed_with_food,left_trap,net_energy"
        ),
        Output::Diagnostics => {
            write!(out, "first_new_probe")?;
            for marker in 0..2 {
                for command in 0..2 {
                    for pulse in 0..2 {
                        for bait in ["trap", "food"] {
                            write!(out, ",m{marker}_c{command}_p{pulse}_{bait}")?;
                        }
                    }
                }
            }
            writeln!(out)
        }
        Output::Trace(_) => writeln!(
            out,
            "marker_on_left,controlled_marker,chosen_marker,position,active_command,replay_command,pulse,payout,stayed,net_energy,probe_cost,decision_tick,feedback_tick,left_food,left_shadow,left_flip,right_food,right_shadow,right_flip"
        ),
    }
}

fn write_prefix(out: &mut impl Write, block: Block, phase: Phase, bout: usize) -> io::Result<()> {
    write!(
        out,
        "{},{},{},{},{},{bout},",
        block.root,
        block.old_marker,
        block.new_marker(),
        block.polarity,
        phase.id(),
    )
}

fn write_assays(out: &mut impl Write, block: Block, row: Snapshot) -> io::Result<()> {
    for (arm, assay) in row
        .assays
        .into_iter()
        .chain(row.frozen_new.map(|assay| (Arm::FrozenNew, assay)))
    {
        write_prefix(out, block, row.phase, row.bout)?;
        write_assay(out, arm, assay)?;
    }
    Ok(())
}

fn write_assay(out: &mut impl Write, arm: Arm, assay: Assay) -> io::Result<()> {
    let [old_left, old_right] = assay.new_by_old_side;
    let [layout_0, layout_1, layout_2, layout_3] = assay.new_by_layout;
    writeln!(
        out,
        "{},{},{old_left},{old_right},{layout_0},{layout_1},{layout_2},{layout_3},{},{},{},{}",
        arm.id(),
        assay.new_choices,
        assay.food,
        assay.stayed_with_food,
        assay.left_trap,
        assay.net_energy
    )
}

fn write_diagnostics(out: &mut impl Write, block: Block, row: Snapshot) -> io::Result<()> {
    write_prefix(out, block, row.phase, row.bout)?;
    if let Some(first) = row.visits.first_new {
        write!(out, "{first}")?;
    }
    for count in row.visits.counts {
        write!(out, ",{count}")?;
    }
    writeln!(out)
}

pub(super) fn write_trace(
    out: &mut impl Write,
    block: Block,
    phase: Phase,
    bout: usize,
    row: Probe,
) -> io::Result<()> {
    write_prefix(out, block, phase, bout)?;
    let [
        (left_food, left_shadow, left_flip),
        (right_food, right_shadow, right_flip),
    ] = row.world();
    writeln!(
        out,
        "{},{},{},{},{},{},{},{},{},{},{},{DECISION_TICK},{FIRST_PAYOUT_TICK},{},{left_shadow},{left_flip},{},{right_shadow},{right_flip}",
        row.marker_on_left(),
        row.controlled_marker,
        row.marker(),
        row.position(),
        row.command,
        row.replay_command,
        row.pulse(),
        row.payout(),
        u8::from(row.stayed),
        row.net_energy(),
        row.cost(),
        u8::from(left_food),
        u8::from(right_food),
    )
}
