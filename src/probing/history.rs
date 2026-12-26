//! Stage 8 uses the Stage 7 learner with an acquisition schedule symmetric under replay.

use super::{
    ACQUISITION_BLOCKS, ACQUISITION_POSITIONS, Arm, Convention, Feedback, Learner, PAYOUT,
    PROBE_COST, SplitMix64, TRANSFER_BOUTS, Trial, bit, flip, marker_at, shuffle,
};

pub const FIRST_TRAINING_SEED: u64 = 6000;
pub const FIRST_TRANSFER_SEED: u64 = 7000;
pub const SEED_PAIRS: usize = 512;
const ASSIGNMENT_SEED: u64 = 82008;
const TRANSFER_POSITIONS: [[usize; 2]; 4] = [[6, 14], [12, 20], [22, 30], [28, 36]];

#[derive(Clone, Copy)]
pub struct Acquisition {
    pub training_seed: u64,
    pub transfer_seed: u64,
    pub exposure: usize,
    pub position: usize,
    pub marker: usize,
    pub informative_marker: usize,
    pub donor_direction: usize,
    pub replay_direction: usize,
    pub shadow_direction: usize,
    pub flipped: usize,
    pub polarity: usize,
    pub probe_cost: i16,
    pub pulse: usize,
    pub payout: i16,
}

fn assignments() -> [usize; SEED_PAIRS] {
    let mut assignments = std::array::from_fn(|pair| pair & 1);
    shuffle(&mut assignments, &mut SplitMix64(ASSIGNMENT_SEED));
    assignments
}

pub(super) fn convention(training_seed: u64, informative: usize) -> Convention {
    Convention {
        informative,
        polarity: bit(&mut SplitMix64(training_seed ^ 0x182a_b355_2ffe_4195)),
    }
}

pub(super) fn response(
    convention: Convention,
    marker: usize,
    direction: usize,
    food: bool,
    shadow_direction: usize,
    flipped: usize,
) -> usize {
    let acting_direction = if marker == convention.informative {
        direction
    } else {
        shadow_direction
    };
    usize::from(food) ^ acting_direction ^ convention.polarity ^ flipped
}

fn acquire(
    training_seed: u64,
    transfer_seed: u64,
    convention: Convention,
    record: impl FnMut(Acquisition),
) {
    acquire_blocks(
        training_seed,
        transfer_seed,
        convention,
        ACQUISITION_BLOCKS,
        0,
        record,
    );
}

pub(super) fn acquire_blocks(
    training_seed: u64,
    transfer_seed: u64,
    convention: Convention,
    blocks: usize,
    stream_salt: u64,
    mut record: impl FnMut(Acquisition),
) {
    let mut schedule_rng = SplitMix64(training_seed ^ 0x9a9c_8289_142c_3f6b ^ stream_salt);
    let mut noise_rng = SplitMix64(training_seed ^ 0x58ee_113a_f59b_c13d ^ stream_salt);
    for block in 0..blocks {
        let mut schedule = std::array::from_fn::<_, 32, _>(|index| index);
        shuffle(&mut schedule, &mut schedule_rng);
        for (index, flags) in schedule.into_iter().enumerate() {
            let position = ACQUISITION_POSITIONS[flags & 1];
            let marker = marker_at(ACQUISITION_POSITIONS, block & 1, position);
            let food = flags & 2 != 0;
            let donor_direction = (flags >> 2) & 1;
            let replay_direction = (flags >> 3) & 1;
            let shadow_direction = (flags >> 4) & 1;
            let flipped = flip(&mut noise_rng);
            record(Acquisition {
                training_seed,
                transfer_seed,
                exposure: block * 32 + index + 1,
                position,
                marker,
                informative_marker: convention.informative,
                donor_direction,
                replay_direction,
                shadow_direction,
                flipped,
                polarity: convention.polarity,
                probe_cost: PROBE_COST,
                pulse: response(
                    convention,
                    marker,
                    donor_direction,
                    food,
                    shadow_direction,
                    flipped,
                ),
                payout: if food { PAYOUT } else { -PAYOUT },
            });
        }
    }
}

pub fn acquisition_records(mut record: impl FnMut(Acquisition)) {
    for (offset, marker) in assignments().into_iter().enumerate() {
        let training_seed = FIRST_TRAINING_SEED + offset as u64;
        let transfer_seed = FIRST_TRANSFER_SEED + offset as u64;
        acquire(
            training_seed,
            transfer_seed,
            convention(training_seed, marker),
            &mut record,
        );
    }
}

pub fn run(mut record: impl FnMut(Trial)) {
    for (offset, marker) in assignments().into_iter().enumerate() {
        let training_seed = FIRST_TRAINING_SEED + offset as u64;
        let transfer_seed = FIRST_TRANSFER_SEED + offset as u64;
        run_pair(training_seed, transfer_seed, marker, &mut record);
    }
}

fn run_pair(
    training_seed: u64,
    transfer_seed: u64,
    informative_marker: usize,
    mut record: impl FnMut(Trial),
) {
    let convention = convention(training_seed, informative_marker);
    let mut active = Learner::default();
    let mut replay = Learner::default();
    acquire(training_seed, transfer_seed, convention, |row| {
        // A single feedback record is delivered to both learners.
        let feedback = Feedback {
            marker: row.marker,
            pulse: row.pulse,
            payout: row.payout,
        };
        active.observe(row.donor_direction, feedback);
        replay.observe(row.replay_direction, feedback);
    });

    let mut schedule_rng = SplitMix64(transfer_seed ^ 0xd871_1cca_4200_6519);
    let mut noise = SplitMix64(transfer_seed ^ 0x1b24_083b_33fe_982a);
    let mut schedule = std::array::from_fn::<_, TRANSFER_BOUTS, _>(|index| index & 31);
    shuffle(&mut schedule, &mut schedule_rng);
    for (index, flags) in schedule.into_iter().enumerate() {
        let positions = TRANSFER_POSITIONS[flags & 3];
        let marker_on_left = (flags >> 2) & 1;
        let food_by_marker = [flags & 8 != 0, flags & 16 != 0];
        let shadows = [bit(&mut noise), bit(&mut noise)];
        let flips: [[usize; 2]; 2] = std::array::from_fn(|_| [flip(&mut noise), flip(&mut noise)]);
        let ties = [bit(&mut schedule_rng), bit(&mut schedule_rng)];

        for (arm, learner) in [(Arm::Active, &active), (Arm::Replay, &replay)] {
            // Choice reads frozen counts before the live response or outcome is available.
            let (chosen_marker, direction) = learner.choose(ties);
            let food = food_by_marker[chosen_marker];
            let pulse = response(
                convention,
                chosen_marker,
                direction,
                food,
                shadows[chosen_marker],
                flips[chosen_marker][direction],
            );
            let stayed = learner.stay_value(chosen_marker, direction, pulse) > 0.0;
            let payout = if food { PAYOUT } else { -PAYOUT };
            record(Trial {
                training_seed,
                transfer_seed,
                bout: index + 1,
                arm,
                left_position: positions[0],
                right_position: positions[1],
                marker_on_left,
                food_by_marker,
                informative_marker,
                chosen_marker,
                chosen_position: positions[usize::from(chosen_marker != marker_on_left)],
                direction,
                pulse,
                food,
                stayed,
                net_energy: i16::from(stayed) * payout - PROBE_COST,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn informative_pulse_reverses_with_direction_but_shadow_pulse_does_not() {
        let convention = convention(8100, 1);
        for marker in 0..2 {
            for food in [false, true] {
                for shadow in 0..2 {
                    for flipped in 0..2 {
                        let left = response(convention, marker, 0, food, shadow, flipped);
                        let right = response(convention, marker, 1, food, shadow, flipped);
                        assert_eq!(left ^ right, usize::from(marker == convention.informative));
                    }
                }
            }
        }
    }

    #[test]
    fn acquisition_crosses_all_commands_for_each_marker_and_bait() {
        let mut counts = [[[[[0; 2]; 2]; 2]; 2]; 2];
        acquire(8100, 9100, convention(8100, 0), |row| {
            counts[row.marker][usize::from(row.payout > 0)][row.donor_direction]
                [row.replay_direction][row.shadow_direction] += 1;
        });
        assert_eq!(counts, [[[[[ACQUISITION_BLOCKS; 2]; 2]; 2]; 2]; 2]);
    }

    #[test]
    fn assignments_are_balanced_and_transfer_pairs_are_matched() {
        assert_eq!(assignments().iter().sum::<usize>(), SEED_PAIRS / 2);
        for marker in 0..2 {
            let mut records = Vec::new();
            run_pair(8100, 9100, marker, |row| records.push(row));
            let mut counts = [[[[0; 2]; 2]; 2]; 4];
            assert_eq!(records.len(), 2 * TRANSFER_BOUTS);
            for pair in records.chunks_exact(2) {
                let [active, replay] = pair else {
                    unreachable!()
                };
                assert_eq!((active.arm, replay.arm), (Arm::Active, Arm::Replay));
                assert_eq!(active.informative_marker, marker);
                assert_eq!(active.informative_marker, replay.informative_marker);
                assert_eq!(active.food_by_marker, replay.food_by_marker);
                assert_eq!(active.marker_on_left, replay.marker_on_left);
                let positions = [active.left_position, active.right_position];
                assert_eq!(positions, [replay.left_position, replay.right_position]);
                assert!(
                    positions
                        .iter()
                        .all(|pos| !ACQUISITION_POSITIONS.contains(pos))
                );
                let geometry = TRANSFER_POSITIONS
                    .iter()
                    .position(|pair| *pair == positions)
                    .unwrap();
                counts[geometry][active.marker_on_left][usize::from(active.food_by_marker[0])]
                    [usize::from(active.food_by_marker[1])] += 1;
            }
            assert_eq!(counts, [[[[2; 2]; 2]; 2]; 4]);
        }
    }
}
