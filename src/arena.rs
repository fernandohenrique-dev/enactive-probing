pub const ARENA_CELLS: usize = 41;
pub const MAX_TICKS: usize = 10_000;
pub(crate) const START: usize = ARENA_CELLS / 2;
pub(crate) const PATCH_COUNT: usize = 6;
const SITES: [usize; PATCH_COUNT] = [4, 10, 16, 24, 30, 36];
const NOISE_RADIUS: u64 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Bait {
    Nutrient { ready_at: usize },
    Trap { accelerates_at: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Patch {
    pub position: usize,
    pub bait: Bait,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BaitTiming {
    #[default]
    Original,
    /// First nutrient payouts occur three ticks later.
    NutrientDelay,
    /// The higher trap damage rate starts two ticks earlier.
    EarlierTrapDamage,
    /// First nutrient payouts occur three ticks later and trap damage rises two ticks earlier.
    Shifted,
}

impl BaitTiming {
    pub const ALL: [Self; 4] = [
        Self::Original,
        Self::NutrientDelay,
        Self::EarlierTrapDamage,
        Self::Shifted,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Original => "original",
            Self::NutrientDelay => "nutrient-delay",
            Self::EarlierTrapDamage => "earlier-trap-damage",
            Self::Shifted => "both-shifts",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scenario {
    seed: u64,
    pub(crate) patches: [Patch; PATCH_COUNT],
    noise: Vec<[i8; ARENA_CELLS]>,
}

impl Scenario {
    /// Generates one immutable arena and one noise sample per tick and cell.
    pub fn new(seed: u64, ticks: usize) -> Result<Self, &'static str> {
        Self::with_timing(seed, ticks, BaitTiming::Original)
    }

    pub fn with_timing(seed: u64, ticks: usize, timing: BaitTiming) -> Result<Self, &'static str> {
        if !(1..=MAX_TICKS).contains(&ticks) {
            return Err("the tick count must be between 1 and 10,000");
        }

        let mut layout = SplitMix64(seed ^ 0x243f_6a88_85a3_08d3);
        let mut sites = SITES;
        for index in (1..PATCH_COUNT).rev() {
            let other = (layout.next() % (index as u64 + 1)) as usize;
            sites.swap(index, other);
        }

        let (nutrient_delay, earlier_trap_damage) = match timing {
            BaitTiming::Original => (0, 0),
            BaitTiming::NutrientDelay => (3, 0),
            BaitTiming::EarlierTrapDamage => (0, 2),
            BaitTiming::Shifted => (3, 2),
        };
        let patches = std::array::from_fn(|index| Patch {
            position: sites[index],
            bait: if index < PATCH_COUNT / 2 {
                Bait::Nutrient {
                    ready_at: 3 + (layout.next() % 7) as usize + nutrient_delay,
                }
            } else {
                Bait::Trap {
                    accelerates_at: 5 + (layout.next() % 4) as usize - earlier_trap_damage,
                }
            },
        });

        // A separate stream preserves the noise field when timing conditions change.
        let mut noise_rng = SplitMix64(seed ^ 0x1319_8a2e_0370_7344);
        let noise = (0..ticks)
            .map(|_| {
                std::array::from_fn(|_| {
                    (noise_rng.next() % (2 * NOISE_RADIUS + 1)) as i8 - NOISE_RADIUS as i8
                })
            })
            .collect();

        Ok(Self {
            seed,
            patches,
            noise,
        })
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn ticks(&self) -> usize {
        self.noise.len()
    }

    /// The exogenous spatial field for a zero-based tick, indexed by cell.
    pub fn noise_frame(&self, tick: usize) -> Option<&[i8; ARENA_CELLS]> {
        self.noise.get(tick)
    }

    pub(crate) fn noise_frames(&self) -> impl Iterator<Item = &[i8; ARENA_CELLS]> {
        self.noise.iter()
    }
}

/// Fixed, local PRNG. Policies have no access to either generator.
#[derive(Clone)]
pub(crate) struct SplitMix64(pub(crate) u64);

impl SplitMix64 {
    pub(crate) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut value = self.0;
        value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        value ^ (value >> 31)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_timing_conditions_keep_each_bait_site_and_noise_sample() {
        let conditions = [
            (BaitTiming::NutrientDelay, 3, 0),
            (BaitTiming::EarlierTrapDamage, 0, 2),
            (BaitTiming::Shifted, 3, 2),
        ];
        for seed in (2000..=2511).chain(3000..=3511) {
            let original = Scenario::new(seed, 120).unwrap();
            for (timing, nutrient_delay, earlier_trap_damage) in conditions {
                let shifted = Scenario::with_timing(seed, 120, timing).unwrap();
                assert_eq!(original.seed, shifted.seed);
                assert_eq!(original.noise, shifted.noise);
                for (a, b) in original.patches.iter().zip(shifted.patches) {
                    assert_eq!(a.position, b.position);
                    let expected = match a.bait {
                        Bait::Nutrient { ready_at } => Bait::Nutrient {
                            ready_at: ready_at + nutrient_delay,
                        },
                        Bait::Trap { accelerates_at } => Bait::Trap {
                            accelerates_at: accelerates_at - earlier_trap_damage,
                        },
                    };
                    assert_eq!(b.bait, expected);
                }
            }
        }
    }
}
