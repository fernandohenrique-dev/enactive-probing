//! Stage 9 changes the contingency while both learners retain their acquisition history.

use super::{
    ACQUISITION_BLOCKS, Arm, Convention, Feedback, Learner, PAYOUT, PROBE_COST, SplitMix64, bit,
    flip, history, shuffle,
};

pub const FIRST_TRAINING_SEED: u64 = 10000;
pub const FIRST_ASSAY_SEED: u64 = 13000;
pub const SEED_PAIRS: usize = 2048;
pub const ASSAY_BOUTS: usize = 32;
pub const CHECKPOINTS: [usize; 5] = [0, 64, 128, 256, 512];

const ASSIGNMENT_SEED: u64 = 92009;
const UPDATE_STREAM: u64 = 0x4316_cf22_1ed7_8cb9;
const ASSAY_POSITIONS: [[usize; 2]; 4] = [[3, 11], [9, 17], [23, 31], [30, 38]];
const INITIAL_EXPOSURES: usize = ACQUISITION_BLOCKS * 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Condition {
    Reversal,
    Sham,
}

impl Condition {
    pub const fn id(self) -> &'static str {
        match self {
            Self::Reversal => "true-reversal",
            Self::Sham => "sham",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PairDesign {
    pub training_seed: u64,
    pub assay_seed: u64,
    pub old_marker: usize,
    pub condition: Condition,
}

impl PairDesign {
    pub fn new_marker(self) -> usize {
        self.old_marker ^ 1
    }

    pub fn direction(self) -> &'static str {
        if self.old_marker == 0 {
            "A-to-B"
        } else {
            "B-to-A"
        }
    }

    fn convention(self, after_training_boundary: bool) -> Convention {
        let controlled_marker = if after_training_boundary && self.condition == Condition::Reversal
        {
            self.new_marker()
        } else {
            self.old_marker
        };
        history::convention(self.training_seed, controlled_marker)
    }
}

fn designs() -> impl Iterator<Item = PairDesign> {
    let mut assignments = std::array::from_fn::<_, SEED_PAIRS, _>(|pair| pair & 3);
    shuffle(&mut assignments, &mut SplitMix64(ASSIGNMENT_SEED));
    assignments
        .into_iter()
        .enumerate()
        .map(|(i, assignment)| PairDesign {
            training_seed: FIRST_TRAINING_SEED + i as u64,
            assay_seed: FIRST_ASSAY_SEED + i as u64,
            old_marker: assignment / 2,
            condition: if assignment & 1 == 0 {
                Condition::Reversal
            } else {
                Condition::Sham
            },
        })
}

#[derive(Clone, Copy)]
pub struct Exposure {
    pub design: PairDesign,
    pub exposure: usize,
    pub row: history::Acquisition,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Assessment {
    pub design: PairDesign,
    pub checkpoint: usize,
    pub bout: usize,
    pub arm: Arm,
    pub positions: [usize; 2],
    pub marker_on_left: usize,
    pub food_by_marker: [bool; 2],
    pub chosen_marker: usize,
    pub direction: usize,
    pub pulse: usize,
    pub stayed: bool,
    pub net_energy: i16,
}

impl Assessment {
    pub fn chose_new_marker(self) -> bool {
        self.chosen_marker == self.design.new_marker()
    }

    pub fn chosen_position(self) -> usize {
        self.positions[usize::from(self.marker_on_left != self.chosen_marker)]
    }
}

fn exposures(design: PairDesign, mut record: impl FnMut(Exposure)) {
    for (blocks, salt, after) in [(ACQUISITION_BLOCKS, 0, false), (16, UPDATE_STREAM, true)] {
        let start = if after { INITIAL_EXPOSURES } else { 0 };
        history::acquire_blocks(
            design.training_seed,
            design.assay_seed,
            design.convention(after),
            blocks,
            salt,
            |row| {
                record(Exposure {
                    design,
                    exposure: start + row.exposure,
                    row,
                })
            },
        );
    }
}

pub fn acquisition_records(mut record: impl FnMut(Exposure)) {
    for design in designs() {
        exposures(design, &mut record);
    }
}

pub fn run(mut record: impl FnMut(Assessment)) {
    for design in designs() {
        run_pair(design, &mut record);
    }
}

fn run_pair(design: PairDesign, mut record: impl FnMut(Assessment)) {
    let mut active = Learner::default();
    let mut replay = Learner::default();
    exposures(design, |exposure| {
        let row = exposure.row;
        let feedback = Feedback {
            marker: row.marker,
            pulse: row.pulse,
            payout: row.payout,
        };
        active.observe(row.donor_direction, feedback);
        replay.observe(row.replay_direction, feedback);
        if let Some(checkpoint) = exposure.exposure.checked_sub(INITIAL_EXPOSURES)
            && CHECKPOINTS.contains(&checkpoint)
        {
            assess(design, checkpoint, &active, &replay, &mut record);
        }
    });
}

fn assess(
    design: PairDesign,
    checkpoint: usize,
    active: &Learner,
    replay: &Learner,
    mut record: impl FnMut(Assessment),
) {
    let convention = design.convention(checkpoint != 0);
    // Recreate the same held-out scenes at each checkpoint without advancing training.
    let mut schedule_rng = SplitMix64(design.assay_seed ^ 0xd871_1cca_4200_6519);
    let mut noise = SplitMix64(design.assay_seed ^ 0x1b24_083b_33fe_982a);
    let mut schedule = std::array::from_fn::<_, ASSAY_BOUTS, _>(|index| index);
    shuffle(&mut schedule, &mut schedule_rng);
    for (i, flags) in schedule.into_iter().enumerate() {
        let positions = ASSAY_POSITIONS[flags & 3];
        let marker_on_left = (flags >> 2) & 1;
        let food_by_marker = [flags & 8 != 0, flags & 16 != 0];
        let shadow = [bit(&mut noise), bit(&mut noise)];
        let flips: [[usize; 2]; 2] = std::array::from_fn(|_| [flip(&mut noise), flip(&mut noise)]);
        let ties = [bit(&mut schedule_rng), bit(&mut schedule_rng)];

        for (arm, learner) in [(Arm::Active, active), (Arm::Replay, replay)] {
            let (chosen_marker, direction) = learner.choose(ties);
            let food = food_by_marker[chosen_marker];
            let pulse = history::response(
                convention,
                chosen_marker,
                direction,
                food,
                shadow[chosen_marker],
                flips[chosen_marker][direction],
            );
            let stayed = learner.stay_value(chosen_marker, direction, pulse) > 0.0;
            let payout = if food { PAYOUT } else { -PAYOUT };
            record(Assessment {
                design,
                checkpoint,
                bout: i + 1,
                arm,
                positions,
                marker_on_left,
                food_by_marker,
                chosen_marker,
                direction,
                pulse,
                stayed,
                net_energy: i16::from(stayed) * payout - PROBE_COST,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(condition: Condition) -> PairDesign {
        PairDesign {
            training_seed: 16000,
            assay_seed: 16001,
            old_marker: 1,
            condition,
        }
    }

    #[test]
    fn four_cells_contain_512_pairs_each() {
        let mut counts = [[0; 2]; 2];
        for pair in designs() {
            counts[pair.old_marker][usize::from(pair.condition == Condition::Sham)] += 1;
        }
        assert_eq!(counts, [[512; 2]; 2]);
    }

    #[test]
    fn only_real_reversal_switches_control_and_old_marker_is_fixed() {
        for condition in [Condition::Reversal, Condition::Sham] {
            let design = fixture(condition);
            let mut total = 0;
            exposures(design, |exposure| {
                total += 1;
                assert_eq!(total, exposure.exposure);
                assert_eq!(exposure.design.old_marker, 1);
                let expected = if total > INITIAL_EXPOSURES && condition == Condition::Reversal {
                    0
                } else {
                    1
                };
                assert_eq!(exposure.row.informative_marker, expected);
            });
            assert_eq!(total, INITIAL_EXPOSURES + CHECKPOINTS[4]);
        }
    }

    #[test]
    fn checkpoints_share_held_out_scenes_and_do_not_change_learned_counts() {
        let design = fixture(Condition::Reversal);
        let mut active = Learner::default();
        let mut replay = Learner::default();
        let example = Feedback {
            marker: 1,
            pulse: 0,
            payout: PAYOUT,
        };
        active.observe(1, example);
        replay.observe(0, example);
        let (active_counts, replay_counts) = (active.counts, replay.counts);
        assess(design, 0, &active, &replay, |_| {});
        assess(design, 512, &active, &replay, |_| {});
        assert_eq!(active.counts, active_counts);
        assert_eq!(replay.counts, replay_counts);

        let mut rows = Vec::new();
        run_pair(design, |row| rows.push(row));
        let collect = |checkpoint| rows.iter().filter(move |r| r.checkpoint == checkpoint);
        assert_eq!(rows.len(), CHECKPOINTS.len() * ASSAY_BOUTS * 2);
        for checkpoint in CHECKPOINTS {
            for (pre, observed) in collect(0).zip(collect(checkpoint)) {
                assert_eq!(pre.bout, observed.bout);
                assert_eq!(pre.arm, observed.arm);
                assert_eq!(pre.positions, observed.positions);
                assert_eq!(pre.marker_on_left, observed.marker_on_left);
                assert_eq!(pre.food_by_marker, observed.food_by_marker);
                assert!(
                    observed
                        .positions
                        .iter()
                        .all(|pos| !super::super::ACQUISITION_POSITIONS.contains(pos))
                );
            }
        }
    }
}
