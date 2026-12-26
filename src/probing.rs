pub mod discovery;
pub mod history;
pub mod reversal;

use crate::arena::{PATCH_COUNT, SplitMix64};
use crate::policy::{Controller, Cue, FIXED_DWELL_TICKS, Observation, Policy};

pub const FIRST_TRAINING_SEED: u64 = 4000;
pub const FIRST_TRANSFER_SEED: u64 = 5000;
pub const DEFAULT_SEED_PAIRS: usize = 512;
pub const TRANSFER_BOUTS: usize = 64;
pub const DECISION_TICK: usize = 6;
pub const FIRST_PAYOUT_TICK: usize = 8;

const ACQUISITION_BLOCKS: usize = 8;
const ACQUISITION_POSITIONS: [usize; 2] = [16, 24];
const TRANSFER_POSITIONS: [[usize; 2]; 4] = [[5, 13], [10, 18], [21, 29], [27, 35]];
const PROBE_COST: i16 = 2;
const PAYOUT: i16 = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arm {
    Active,
    Replay,
    M4,
}

impl Arm {
    pub const ALL: [Self; 3] = [Self::Active, Self::Replay, Self::M4];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Replay => "replay",
            Self::M4 => "m4",
        }
    }
}

#[derive(Clone, Copy)]
pub struct Config {
    pub first_transfer_seed: u64,
    pub seed_pairs: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            first_transfer_seed: FIRST_TRANSFER_SEED,
            seed_pairs: DEFAULT_SEED_PAIRS,
        }
    }
}

impl Config {
    pub fn validate(self) -> Result<(), &'static str> {
        if !(1..=1000).contains(&self.seed_pairs) {
            return Err("Stage 7 requires 1 to 1,000 seed pairs");
        }
        if self.first_transfer_seed < FIRST_TRANSFER_SEED {
            return Err("Stage 7 transfer seeds must start at 5000 or above");
        }
        self.first_transfer_seed
            .checked_add(self.seed_pairs as u64 - 1)
            .ok_or("the transfer seed sequence exceeds the maximum 64-bit unsigned integer")?;
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trial {
    pub training_seed: u64,
    pub transfer_seed: u64,
    pub bout: usize,
    pub arm: Arm,
    pub left_position: usize,
    pub right_position: usize,
    pub marker_on_left: usize,
    pub food_by_marker: [bool; 2],
    pub informative_marker: usize,
    pub chosen_marker: usize,
    pub chosen_position: usize,
    /// Zero codes a left probe, one codes a right probe.
    pub direction: usize,
    pub pulse: usize,
    pub food: bool,
    pub stayed: bool,
    pub net_energy: i16,
}

impl Trial {
    pub fn probed_informative(&self) -> bool {
        self.chosen_marker == self.informative_marker
    }
}

#[derive(Clone, Copy)]
struct Convention {
    informative: usize,
    polarity: usize,
}

impl Convention {
    fn new(seed: u64) -> Self {
        let mut rng = SplitMix64(seed ^ 0x182a_b355_2ffe_4195);
        Self {
            informative: bit(&mut rng),
            polarity: bit(&mut rng),
        }
    }

    fn respond(
        self,
        marker: usize,
        direction: usize,
        food: bool,
        sham: usize,
        flip: usize,
    ) -> usize {
        if marker == self.informative {
            usize::from(food) ^ direction ^ self.polarity ^ flip
        } else {
            sham
        }
    }
}

#[derive(Clone, Copy)]
struct Feedback {
    marker: usize,
    pulse: usize,
    payout: i16,
}

#[derive(Clone, Copy)]
struct Exposure {
    position: usize,
    donor_direction: usize,
    replay_direction: usize,
    feedback: Feedback,
}

/// Both learners receive the same feedback tuple. Only their own commands differ.
fn acquire(seed: u64, convention: Convention, observe: impl FnMut(Exposure)) {
    let mut observe = observe;
    let mut schedule_rng = SplitMix64(seed ^ 0x9a9c_8289_142c_3f6b);
    let mut noise_rng = SplitMix64(seed ^ 0x58ee_113a_f59b_c13d);
    // Each block contains every combination of five binary acquisition factors.
    for block in 0..ACQUISITION_BLOCKS {
        let mut schedule = std::array::from_fn::<_, 32, _>(|index| index);
        shuffle(&mut schedule, &mut schedule_rng);
        for trial in schedule {
            let position = ACQUISITION_POSITIONS[trial & 1];
            let marker = marker_at(ACQUISITION_POSITIONS, block & 1, position);
            let food = trial & 2 != 0;
            let donor_direction = (trial >> 2) & 1;
            let replay_direction = (trial >> 3) & 1;
            let sham = (trial >> 4) & 1;
            let pulse =
                convention.respond(marker, donor_direction, food, sham, flip(&mut noise_rng));
            observe(Exposure {
                position,
                donor_direction,
                replay_direction,
                feedback: Feedback {
                    marker,
                    pulse,
                    payout: if food { PAYOUT } else { -PAYOUT },
                },
            });
        }
    }
}

#[derive(Clone, Default)]
struct Learner {
    counts: [[[[u32; 2]; 2]; 2]; 2],
}

impl Learner {
    fn observe(&mut self, direction: usize, feedback: Feedback) {
        self.counts[feedback.marker][direction][feedback.pulse]
            [usize::from(feedback.payout > 0)] += 1;
    }

    fn stay_value(&self, marker: usize, direction: usize, pulse: usize) -> f64 {
        let [harm, food] = self.counts[marker][direction][pulse];
        f64::from(PAYOUT) * (f64::from(food) - f64::from(harm)) / f64::from(food + harm + 2)
    }

    fn probe_value(&self, marker: usize, direction: usize) -> f64 {
        // After observing a pulse, the learner can leave for zero further gain.

        let counts = self.counts[marker][direction].map(|[harm, good]| harm + good + 1);
        let total = f64::from(counts[0] + counts[1]);
        let future_value: f64 = (0..2)
            .map(|pulse| {
                f64::from(counts[pulse]) / total
                    * self.stay_value(marker, direction, pulse).max(0.0)
            })
            .sum();
        future_value - f64::from(PROBE_COST)
    }

    fn choose(&self, ties: [usize; 2]) -> (usize, usize) {
        let mut best = (ties[0], ties[1]);
        for marker in [ties[0], ties[0] ^ 1] {
            for direction in [ties[1], ties[1] ^ 1] {
                if self.probe_value(marker, direction) > self.probe_value(best.0, best.1) {
                    best = (marker, direction);
                }
            }
        }
        best
    }
}

struct Bout {
    position: [usize; 2],
    marker_on_left: usize,
    food: [bool; 2],
    sham: [usize; 2],
    flip: [[usize; 2]; 2],
    ties: [usize; 2],
}

impl Bout {
    fn marker_position(&self, marker: usize) -> usize {
        self.position[usize::from(marker != self.marker_on_left)]
    }

    fn response(&self, convention: Convention, marker: usize, direction: usize) -> usize {
        convention.respond(
            marker,
            direction,
            self.food[marker],
            self.sham[marker],
            self.flip[marker][direction],
        )
    }
}

/// Uses the existing movement and M4 rule. The local pulse modulates the bait cue's
/// positive strength; the only energy feedback at decision time is the probe cost.
fn run_m4(bout: &Bout, convention: Convention) -> (usize, usize, bool) {
    let mut controller = Controller::new(Policy::ReactiveM4, FIXED_DWELL_TICKS);
    let mut position = (bout.position[0] + bout.position[1]) / 2;
    let mut heading = 1;
    for tick in 0..4 {
        let mut cues = [None; PATCH_COUNT];
        for (slot, target) in cues.iter_mut().zip(bout.position) {
            let distance = position.abs_diff(target);
            *slot = (distance <= 5).then_some(Cue {
                position: target,
                signal: 12 - 2 * distance as i16,
            });
        }
        let (motion, _) = controller.step(&Observation {
            tick,
            position,
            heading,
            last_energy_change: -1,
            contact_ticks: 0,
            cues,
        });
        position = position.saturating_add_signed(isize::from(motion));
        heading = motion;
    }
    debug_assert!(bout.position.contains(&position));
    let marker = marker_at(bout.position, bout.marker_on_left, position);
    let direction = bout.ties[1];
    let mut cues = [None; PATCH_COUNT];
    cues[0] = Some(Cue {
        position,
        signal: 12 + bout.response(convention, marker, direction) as i16,
    });
    let (motion, _) = controller.step(&Observation {
        tick: DECISION_TICK,
        position,
        heading,
        last_energy_change: -PROBE_COST,
        contact_ticks: 1,
        cues,
    });
    (marker, direction, motion == 0)
}

pub fn run(config: Config, mut record: impl FnMut(Trial)) -> Result<(), &'static str> {
    config.validate()?;
    for offset in 0..config.seed_pairs as u64 {
        let training_seed = FIRST_TRAINING_SEED + offset;
        let transfer_seed = config.first_transfer_seed + offset;
        let convention = Convention::new(training_seed);
        let mut active = Learner::default();
        let mut replay = Learner::default();
        acquire(training_seed, convention, |trial| {
            debug_assert!(ACQUISITION_POSITIONS.contains(&trial.position));
            active.observe(trial.donor_direction, trial.feedback);
            replay.observe(trial.replay_direction, trial.feedback);
        });

        let mut rng = SplitMix64(transfer_seed ^ 0xd871_1cca_4200_6519);
        let mut noise = SplitMix64(transfer_seed ^ 0x1b24_083b_33fe_982a);
        let mut schedule = std::array::from_fn::<_, TRANSFER_BOUTS, _>(|index| index & 7);
        shuffle(&mut schedule, &mut rng);
        for (index, setup) in schedule.into_iter().enumerate() {
            let bout = Bout {
                position: TRANSFER_POSITIONS
                    [(rng.next() % TRANSFER_POSITIONS.len() as u64) as usize],
                marker_on_left: setup & 1,
                food: [setup & 2 != 0, setup & 4 != 0],
                sham: [bit(&mut noise), bit(&mut noise)],
                flip: std::array::from_fn(|_| [flip(&mut noise), flip(&mut noise)]),
                ties: [bit(&mut rng), bit(&mut rng)],
            };
            debug_assert!(
                bout.position
                    .iter()
                    .all(|pos| !ACQUISITION_POSITIONS.contains(pos))
            );
            // Every arm sees the same bout. Transfer only reads the learned counts.
            for arm in Arm::ALL {
                let (marker, direction, stayed) = match arm {
                    Arm::Active | Arm::Replay => {
                        let learner = if arm == Arm::Active { &active } else { &replay };
                        let (marker, direction) = learner.choose(bout.ties);
                        let pulse = bout.response(convention, marker, direction);
                        (
                            marker,
                            direction,
                            learner.stay_value(marker, direction, pulse) > 0.0,
                        )
                    }
                    Arm::M4 => run_m4(&bout, convention),
                };
                let food = bout.food[marker];
                let payoff = if stayed {
                    if food { PAYOUT } else { -PAYOUT }
                } else {
                    0
                };
                record(Trial {
                    training_seed,
                    transfer_seed,
                    bout: index + 1,
                    arm,
                    left_position: bout.position[0],
                    right_position: bout.position[1],
                    marker_on_left: bout.marker_on_left,
                    food_by_marker: bout.food,
                    informative_marker: convention.informative,
                    chosen_marker: marker,
                    chosen_position: bout.marker_position(marker),
                    direction,
                    pulse: bout.response(convention, marker, direction),
                    food,
                    stayed,
                    net_energy: payoff - PROBE_COST,
                });
            }
        }
    }
    Ok(())
}

fn marker_at(positions: [usize; 2], marker_on_left: usize, position: usize) -> usize {
    marker_on_left ^ usize::from(position == positions[1])
}

fn bit(rng: &mut SplitMix64) -> usize {
    (rng.next() & 1) as usize
}

fn flip(rng: &mut SplitMix64) -> usize {
    usize::from(rng.next() & 7 == 0)
}

fn shuffle<T>(items: &mut [T], rng: &mut SplitMix64) {
    for index in (1..items.len()).rev() {
        let target = (rng.next() % (index as u64 + 1)) as usize;
        items.swap(index, target);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replay_keeps_pulse_and_payout_but_balances_its_commands_against_the_donor() {
        let convention = Convention {
            informative: 1,
            polarity: 0,
        };
        let mut exposure = [[[[0; 2]; 2]; 2]; 2];
        let mut mismatched = 0;
        acquire(FIRST_TRAINING_SEED, convention, |trial| {
            let food = usize::from(trial.feedback.payout > 0);
            exposure[trial.feedback.marker][food][trial.donor_direction][trial.replay_direction] +=
                1;
            mismatched += usize::from(trial.donor_direction != trial.replay_direction);
            assert!(ACQUISITION_POSITIONS.contains(&trial.position));
        });
        assert_eq!(exposure, [[[[ACQUISITION_BLOCKS * 2; 2]; 2]; 2]; 2]);
        assert_eq!(mismatched, ACQUISITION_BLOCKS * 16);
    }

    #[test]
    fn balanced_sham_exposures_leave_replay_no_estimated_gain_from_that_probe() {
        for seed in FIRST_TRAINING_SEED..FIRST_TRAINING_SEED + DEFAULT_SEED_PAIRS as u64 {
            let convention = Convention::new(seed);
            let sham = convention.informative ^ 1;
            let mut replay = Learner::default();
            acquire(seed, convention, |trial| {
                replay.observe(trial.replay_direction, trial.feedback)
            });
            for direction in 0..2 {
                assert_eq!(replay.probe_value(sham, direction), -f64::from(PROBE_COST));
            }
        }
    }

    #[test]
    fn transfer_is_deterministic_and_uses_new_geometry_and_shared_bait() {
        let config = Config {
            seed_pairs: 2,
            ..Config::default()
        };
        let collect = || {
            let mut trials = Vec::new();
            run(config, |trial| trials.push(trial)).unwrap();
            trials
        };
        let trials = collect();
        assert_eq!(trials, collect());
        assert_eq!(trials.len(), 2 * TRANSFER_BOUTS * Arm::ALL.len());
        for pair in trials.chunks_exact(3) {
            let first = &pair[0];
            for (row, arm) in pair.iter().zip(Arm::ALL) {
                assert_eq!(row.arm, arm);
                assert_eq!(row.transfer_seed, first.transfer_seed);
                assert_ne!(row.transfer_seed, row.training_seed);
                assert_eq!(row.bout, first.bout);
                assert_eq!(row.food_by_marker, first.food_by_marker);
                assert_eq!(row.food, row.food_by_marker[row.chosen_marker]);
                assert_eq!(row.left_position, first.left_position);
                assert_eq!(row.right_position, first.right_position);
                assert!(!ACQUISITION_POSITIONS.contains(&row.chosen_position));
                if row.arm == Arm::M4 {
                    assert_eq!(row.chosen_position, row.left_position);
                    assert!(row.stayed);
                }
            }
        }
    }
}
