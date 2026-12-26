use crate::arena::ARENA_CELLS;

const DAMAGE_THRESHOLD: i16 = 12;
const AVOID_TICKS: usize = 20;
pub const FIXED_DWELL_TICKS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Policy {
    Reactive,
    ReactiveFixedDwell,
    ReactiveM4,
}

#[derive(Clone, Copy)]
pub(crate) struct Cue {
    pub position: usize,
    pub signal: i16,
}

/// Inputs available to the agent. Bait type and future payoffs are world state.
pub(crate) struct Observation {
    pub tick: usize,
    pub position: usize,
    pub heading: i8,
    pub last_energy_change: i16,
    pub contact_ticks: usize,
    pub cues: [Option<Cue>; crate::arena::PATCH_COUNT],
}

pub(crate) struct Controller {
    policy: Policy,
    fixed_dwell_ticks: usize,
    evidence: i16,
    avoid_until: [usize; ARENA_CELLS],
}

impl Controller {
    pub fn new(policy: Policy, fixed_dwell_ticks: usize) -> Self {
        Self {
            policy,
            fixed_dwell_ticks,
            evidence: 0,
            avoid_until: [0; ARENA_CELLS],
        }
    }

    pub fn step(&mut self, observation: &Observation) -> (i8, bool) {
        let on_bait = observation.cues.iter().flatten().any(|cue| {
            cue.position == observation.position
                && self.avoid_until[cue.position] <= observation.tick
        });
        let interrupted = match self.policy {
            Policy::Reactive => false,
            Policy::ReactiveFixedDwell => {
                on_bait && observation.contact_ticks >= self.fixed_dwell_ticks
            }
            Policy::ReactiveM4 => {
                // Use the last realized energy change while the agent remains in contact.
                self.evidence = if on_bait {
                    (self.evidence - observation.last_energy_change).max(0)
                } else {
                    0
                };
                self.evidence >= DAMAGE_THRESHOLD
            }
        };

        if interrupted {
            self.avoid_until[observation.position] = observation.tick + AVOID_TICKS;
            self.evidence = 0;
        }

        let target = observation
            .cues
            .iter()
            .flatten()
            .filter(|cue| cue.signal > 0 && self.avoid_until[cue.position] <= observation.tick)
            .max_by_key(|cue| {
                (
                    cue.signal,
                    std::cmp::Reverse(observation.position.abs_diff(cue.position)),
                    std::cmp::Reverse(cue.position),
                )
            });

        let fallback = match observation.position {
            0 => 1,
            position if position == ARENA_CELLS - 1 => -1,
            _ => observation.heading,
        };

        let movement = target.map_or(fallback, |cue| {
            (cue.position as i8 - observation.position as i8).signum()
        });
        (movement, interrupted)
    }
}
