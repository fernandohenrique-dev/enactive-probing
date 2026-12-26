use std::num::NonZeroUsize;

mod arena;
mod policy;
pub mod probing;

pub use arena::{ARENA_CELLS, BaitTiming, MAX_TICKS, Scenario};
pub use policy::{FIXED_DWELL_TICKS, Policy};

use arena::{Bait, PATCH_COUNT, START};
use policy::{Controller, Cue, Observation};

pub const SWEEP_MAX_DWELL: usize = 13;
pub const VALIDATION_FIRST_SEED: u64 = 3000;
pub const VALIDATION_SEEDS: usize = 512;

const INITIAL_ENERGY: i16 = 180;
const MAX_ENERGY: i16 = 240;
const BASAL_COST: i16 = 1;
const MAX_PAYMENTS: usize = 5;
const SENSOR_RANGE: usize = 5;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Episode {
    pub final_energy: i16,
    /// Sum of end-of-tick energy over the fixed horizon, including zeros after collapse.
    pub energy_sum: u64,
    pub collapse_tick: Option<usize>,
    /// Number of ticks started alive, including the tick that causes collapse.
    pub ticks_alive: usize,
    pub trap_ticks: usize,
    pub nutrient_encounters: usize,
    /// Departures before the first food payment, excluding ends by collapse or horizon.
    pub early_departures: usize,
    pub censored_nutrient_encounters: usize,
    pub nutrient_payments: usize,
    pub m4_interruptions: usize,
    pub fixed_dwell_departures: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pair {
    pub reactive: Episode,
    pub reactive_m4: Episode,
}

pub fn run_pair(scenario: &Scenario) -> Pair {
    run_pair_with(scenario, Policy::Reactive)
}

pub fn run_fixed_dwell_pair(scenario: &Scenario) -> Pair {
    run_pair_with(scenario, Policy::ReactiveFixedDwell)
}

pub fn run_fixed_dwell_episode(scenario: &Scenario, dwell: NonZeroUsize) -> Episode {
    simulate(scenario, Policy::ReactiveFixedDwell, dwell.get())
}

fn run_pair_with(scenario: &Scenario, reactive_policy: Policy) -> Pair {
    Pair {
        reactive: run_episode(scenario, reactive_policy),
        reactive_m4: run_episode(scenario, Policy::ReactiveM4),
    }
}

#[derive(Clone, Copy)]
struct Contact {
    patch: usize,
    ticks: usize,
    paid: bool,
}

pub fn run_episode(scenario: &Scenario, policy: Policy) -> Episode {
    simulate(scenario, policy, FIXED_DWELL_TICKS)
}

fn simulate(scenario: &Scenario, policy: Policy, fixed_dwell_ticks: usize) -> Episode {
    let mut result = Episode::default();
    let mut controller = Controller::new(policy, fixed_dwell_ticks);
    let mut energy = INITIAL_ENERGY;
    let mut position = START;
    let mut heading = 1;
    let mut contact: Option<Contact> = None;
    let mut last_energy_change = 0;
    let mut remaining_payments = [MAX_PAYMENTS; PATCH_COUNT];

    for (tick, noise) in scenario.noise_frames().enumerate() {
        result.ticks_alive += 1;
        let cues = std::array::from_fn(|index| {
            let patch = scenario.patches[index];
            let distance = position.abs_diff(patch.position);
            (distance <= SENSOR_RANGE && remaining_payments[index] > 0).then(|| Cue {
                position: patch.position,
                signal: 12 - 2 * distance as i16 + i16::from(noise[patch.position]),
            })
        });
        let (movement, interrupted) = controller.step(&Observation {
            tick,
            position,
            heading,
            last_energy_change,
            contact_ticks: contact.map_or(0, |current| current.ticks),
            cues,
        });
        if interrupted {
            match policy {
                Policy::Reactive => {}
                Policy::ReactiveFixedDwell => result.fixed_dwell_departures += 1,
                Policy::ReactiveM4 => result.m4_interruptions += 1,
            }
        }
        if movement != 0 {
            heading = movement;
            position = position
                .saturating_add_signed(isize::from(movement))
                .min(ARENA_CELLS - 1);
        }

        let patch_here = scenario
            .patches
            .iter()
            .enumerate()
            .position(|(index, patch)| patch.position == position && remaining_payments[index] > 0);
        if contact.map(|current| current.patch) != patch_here {
            if let Some(previous) = contact.take()
                && unpaid_nutrient(previous, scenario)
            {
                result.early_departures += 1;
            }
            if let Some(patch) = patch_here {
                if matches!(scenario.patches[patch].bait, Bait::Nutrient { .. }) {
                    result.nutrient_encounters += 1;
                }
                contact = Some(Contact {
                    patch,
                    ticks: 0,
                    paid: false,
                });
            }
        }

        let previous_energy = energy;
        energy -= BASAL_COST;
        if let Some(current) = &mut contact {
            current.ticks += 1;
            match scenario.patches[current.patch].bait {
                Bait::Nutrient { ready_at } if current.ticks >= ready_at => {
                    current.paid = true;
                    remaining_payments[current.patch] -= 1;
                    result.nutrient_payments += 1;
                    energy += 13;
                }
                Bait::Trap { accelerates_at } => {
                    result.trap_ticks += 1;
                    energy -= if current.ticks >= accelerates_at {
                        8
                    } else {
                        1
                    };
                }
                Bait::Nutrient { .. } => energy -= 1,
            }
        }
        energy = energy.clamp(0, MAX_ENERGY);
        last_energy_change = energy - previous_energy;
        result.energy_sum += energy as u64;
        if energy == 0 {
            result.collapse_tick = Some(tick + 1);
            break;
        }
    }

    if let Some(unresolved) = contact
        && unpaid_nutrient(unresolved, scenario)
    {
        result.censored_nutrient_encounters = 1;
    }
    result.final_energy = energy;
    result
}

fn unpaid_nutrient(contact: Contact, scenario: &Scenario) -> bool {
    !contact.paid && matches!(scenario.patches[contact.patch].bait, Bait::Nutrient { .. })
}

#[cfg(test)]
mod tests {
    use super::*;
    use arena::Patch;

    fn first_bait(bait: Bait, ticks: usize) -> Scenario {
        let mut scenario = Scenario::new(1001, ticks).unwrap();
        for (index, patch) in scenario.patches.iter_mut().enumerate() {
            patch.position = index + 1;
        }
        scenario.patches[0] = Patch { position: 24, bait };
        scenario
    }

    #[test]
    fn scenario_noise_is_reproducible_and_independent_of_episode_length() {
        for seed in [0, 1001, u64::MAX] {
            let long = Scenario::new(seed, 120).unwrap();
            let short = Scenario::new(seed, 8).unwrap();
            assert_eq!(long, Scenario::new(seed, 120).unwrap());
            assert_eq!(long.patches, short.patches);
            for tick in 0..short.ticks() {
                assert_eq!(long.noise_frame(tick), short.noise_frame(tick));
            }
            assert_eq!(short.noise_frame(8), None);
            assert_ne!(long.noise_frame(0), long.noise_frame(1));
            assert!(
                long.noise_frames()
                    .flatten()
                    .all(|value| (-2..=2).contains(value))
            );
        }
        assert_ne!(
            Scenario::new(1001, 8).unwrap().noise_frame(0),
            Scenario::new(1002, 8).unwrap().noise_frame(0)
        );
    }

    #[test]
    fn pair_is_reproducible_regardless_of_evaluation_order() {
        let scenario = Scenario::new(1001, 120).unwrap();
        let untouched = scenario.clone();
        let first_m4 = run_episode(&scenario, Policy::ReactiveM4);
        let first_reactive = run_episode(&scenario, Policy::Reactive);
        let pair = run_pair(&scenario);
        assert_eq!(pair.reactive, first_reactive);
        assert_eq!(pair.reactive_m4, first_m4);
        assert_eq!(pair, run_pair(&scenario));
        assert_eq!(scenario, untouched);
    }

    #[test]
    fn m4_can_leave_a_trap_after_observed_damage() {
        let scenario = first_bait(Bait::Trap { accelerates_at: 6 }, 12);
        let pair = run_pair(&scenario);
        assert_eq!(pair.reactive.trap_ticks, 9);
        assert_eq!(pair.reactive_m4.trap_ticks, 6);
        assert_eq!(pair.reactive.m4_interruptions, 0);
        assert_eq!(pair.reactive_m4.m4_interruptions, 1);
    }

    #[test]
    fn m4_can_mistake_delayed_nutrient_for_a_trap() {
        let scenario = first_bait(Bait::Nutrient { ready_at: 9 }, 12);
        let pair = run_pair(&scenario);
        assert_eq!(pair.reactive.nutrient_payments, 1);
        assert_eq!(pair.reactive.early_departures, 0);
        assert_eq!(pair.reactive_m4.nutrient_payments, 0);
        assert_eq!(pair.reactive_m4.early_departures, 1);
    }

    #[test]
    fn fixed_dwell_leaves_after_six_contact_ticks_with_or_without_damage() {
        let trap = Bait::Trap { accelerates_at: 5 };
        let paying_nutrient = Bait::Nutrient { ready_at: 3 };
        let delayed_nutrient = Bait::Nutrient { ready_at: 8 };
        for bait in [trap, paying_nutrient, delayed_nutrient] {
            let before_departure = run_fixed_dwell_pair(&first_bait(bait, 9));
            assert_eq!(before_departure.reactive.fixed_dwell_departures, 0);
            let after_departure = run_fixed_dwell_pair(&first_bait(bait, 10));
            assert_eq!(after_departure.reactive.fixed_dwell_departures, 1);
            assert_eq!(after_departure.reactive.m4_interruptions, 0);
            assert_eq!(
                after_departure.reactive.early_departures,
                usize::from(bait == delayed_nutrient)
            );
        }
        let pair = run_fixed_dwell_pair(&first_bait(trap, 12));
        assert_eq!(pair.reactive.trap_ticks, FIXED_DWELL_TICKS);
        assert_eq!(pair.reactive_m4.trap_ticks, 5);
    }

    #[test]
    fn configured_dwell_controls_when_the_same_trap_is_left() {
        let scenario = first_bait(Bait::Trap { accelerates_at: 8 }, 18);
        for ticks in [1, 4, 6, 9, 13] {
            let episode = run_fixed_dwell_episode(&scenario, NonZeroUsize::new(ticks).unwrap());
            assert_eq!(episode.fixed_dwell_departures, 1);
            assert_eq!(episode.trap_ticks, ticks);
            if ticks == FIXED_DWELL_TICKS {
                assert_eq!(episode, run_fixed_dwell_pair(&scenario).reactive);
            }
        }
    }

    #[test]
    fn exposure_counts_the_fatal_tick_and_excludes_ticks_after_collapse() {
        let scenario = first_bait(Bait::Trap { accelerates_at: 6 }, 120);
        let episode = run_episode(&scenario, Policy::Reactive);
        assert_eq!(episode.collapse_tick, Some(27));
        assert_eq!(episode.ticks_alive, 27);
        assert_eq!(episode.trap_ticks, 24);
        assert_eq!(episode.final_energy, 0);
    }

    #[test]
    fn a_horizon_during_warmup_is_a_censored_encounter() {
        let scenario = first_bait(Bait::Nutrient { ready_at: 9 }, 5);
        let pair = run_pair(&scenario);
        for episode in [pair.reactive, pair.reactive_m4] {
            assert_eq!(episode.ticks_alive, 5);
            assert_eq!(episode.nutrient_encounters, 1);
            assert_eq!(episode.early_departures, 0);
            assert_eq!(episode.censored_nutrient_encounters, 1);
        }
    }
}
