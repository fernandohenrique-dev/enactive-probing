//! Stage 10. Every online sample is selected by the continuing active learner.

pub mod revisit;

use super::{
    ACQUISITION_POSITIONS, Convention, Feedback, Learner, PAYOUT, PROBE_COST, SplitMix64, bit,
    history, shuffle,
};

pub const FIRST_ROOT: u64 = 20_000;
pub const BLOCKS: usize = 32_768;
pub const ACQUISITION: usize = 512;
pub const CHECKPOINTS: [usize; 8] = [0, 64, 128, 256, 512, 1024, 2048, 4096];
pub const FINAL_BOUT: usize = CHECKPOINTS[CHECKPOINTS.len() - 1];
pub const SCENES: usize = 32;
pub const LAYOUTS: [[usize; 2]; 4] = [[4, 12], [11, 19], [20, 28], [29, 37]];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Block {
    pub root: u64,
    pub old_marker: usize,
    pub polarity: usize,
}

impl Block {
    pub fn new_marker(self) -> usize {
        self.old_marker ^ 1
    }

    fn convention(self, phase: Phase) -> Convention {
        Convention {
            informative: if phase == Phase::Reversal {
                self.new_marker()
            } else {
                self.old_marker
            },
            polarity: self.polarity,
        }
    }
}

pub fn blocks() -> impl Iterator<Item = Block> {
    let mut assignments: Vec<_> = (0..BLOCKS).map(|i| i % 4).collect();
    shuffle(&mut assignments, &mut SplitMix64(102_010));
    assignments.into_iter().enumerate().map(|(i, cell)| Block {
        root: FIRST_ROOT + i as u64,
        old_marker: cell / 2,
        polarity: cell % 2,
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    Acquisition,
    Reversal,
    Sham,
}

impl Phase {
    pub const fn id(self) -> &'static str {
        match self {
            Self::Acquisition => "acquisition",
            Self::Reversal => "true-reversal",
            Self::Sham => "sham",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Arm {
    Active,
    Replay,
    ActionBlind,
    FrozenNew,
}

impl Arm {
    pub const fn id(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Replay => "replay",
            Self::ActionBlind => "action-blind",
            Self::FrozenNew => "frozen-new",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Site {
    food: bool,
    shadow: usize,
    flip: usize,
}

impl Site {
    fn from_draw(draw: u64) -> Self {
        Self {
            food: draw & 1 != 0,
            shadow: ((draw >> 1) & 1) as usize,
            flip: usize::from((draw >> 2) & 7 == 0),
        }
    }

    fn payout(self) -> i16 {
        if self.food { PAYOUT } else { -PAYOUT }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Scene {
    marker_on_left: usize,
    sites: [Site; 2],
    ties: [usize; 2],
}

impl Scene {
    fn side(self, marker: usize) -> usize {
        marker ^ self.marker_on_left
    }

    fn site(self, marker: usize) -> Site {
        self.sites[self.side(marker)]
    }

    fn feedback(self, convention: Convention, marker: usize, command: usize) -> Feedback {
        let site = self.site(marker);
        Feedback {
            marker,
            pulse: history::response(
                convention,
                marker,
                command,
                site.food,
                site.shadow,
                site.flip,
            ),
            payout: site.payout(),
        }
    }
}

#[derive(Clone)]
struct Streams {
    world: SplitMix64,
    ties: SplitMix64,
    replay: SplitMix64,
}

impl Streams {
    fn new(root: u64) -> Self {
        let mut root = SplitMix64(root);
        Self {
            world: SplitMix64(root.next()),
            ties: SplitMix64(root.next()),
            replay: SplitMix64(root.next()),
        }
    }

    fn next(&mut self) -> (Scene, usize) {
        // Draw the full scene by physical site regardless of the learner's choices.
        let draw = self.world.next();
        let ties = self.ties.next();
        (
            Scene {
                marker_on_left: (draw & 1) as usize,
                sites: [Site::from_draw(draw >> 1), Site::from_draw(draw >> 6)],
                ties: [(ties & 1) as usize, ((ties >> 1) & 1) as usize],
            },
            bit(&mut self.replay),
        )
    }
}

#[derive(Clone, Default)]
struct History {
    active: Learner,
    replay: Learner,
    action_blind: Learner,
}

fn probe_in_bout(
    state: &mut History,
    scene: Scene,
    convention: Convention,
    replay_command: usize,
) -> Probe {
    let choice = state.active.choose(scene.ties);
    execute(state, scene, convention, replay_command, choice)
}

fn execute(
    state: &mut History,
    scene: Scene,
    convention: Convention,
    replay_command: usize,
    (marker, command): (usize, usize),
) -> Probe {
    let feedback = scene.feedback(convention, marker, command);
    let stayed = state.active.stay_value(marker, command, feedback.pulse) > 0.0;

    // The selected site's feedback arrives after the decision. The three
    // learners receive the same pulse and signed bait outcome.
    state.active.observe(command, feedback);
    state.replay.observe(replay_command, feedback);
    state.action_blind.observe(0, feedback);
    Probe {
        scene,
        feedback,
        command,
        replay_command,
        stayed,
        controlled_marker: convention.informative,
    }
}

#[derive(Clone, Copy)]
pub struct Probe {
    scene: Scene,
    feedback: Feedback,
    pub command: usize,
    pub replay_command: usize,
    pub stayed: bool,
    pub controlled_marker: usize,
}

impl Probe {
    pub fn marker(self) -> usize {
        self.feedback.marker
    }
    pub fn marker_on_left(self) -> usize {
        self.scene.marker_on_left
    }
    pub fn position(self) -> usize {
        ACQUISITION_POSITIONS[self.scene.side(self.marker())]
    }
    pub fn pulse(self) -> usize {
        self.feedback.pulse
    }
    pub fn payout(self) -> i16 {
        self.feedback.payout
    }
    pub fn cost(self) -> i16 {
        PROBE_COST
    }
    pub fn net_energy(self) -> i16 {
        earned(self.payout(), self.stayed)
    }
    pub fn shadow(self) -> usize {
        self.scene.site(self.marker()).shadow
    }
    pub fn flipped(self) -> usize {
        self.scene.site(self.marker()).flip
    }

    /// Both physical sites, in left-to-right order, for the instrument audit only.
    pub fn world(self) -> [(bool, usize, usize); 2] {
        self.scene
            .sites
            .map(|site| (site.food, site.shadow, site.flip))
    }
}

fn earned(payout: i16, stayed: bool) -> i16 {
    i16::from(stayed) * payout - PROBE_COST
}

fn assay_scenes(block: Block) -> [Scene; SCENES] {
    let mut noise = SplitMix64(block.root ^ 0xfb92_2e28_60fc_49a3);
    std::array::from_fn(|i| {
        let draw = noise.next();
        let mut sites = [Site::from_draw(draw), Site::from_draw(draw >> 5)];
        sites[0].food = i & 8 != 0;
        sites[1].food = i & 16 != 0;
        Scene {
            marker_on_left: block.old_marker ^ ((i >> 2) & 1),
            sites,
            ties: [((draw >> 10) & 1) as usize, ((draw >> 11) & 1) as usize],
        }
    })
}

#[derive(Default, Clone, Copy, Debug, Eq, PartialEq)]
pub struct Assay {
    pub new_choices: u16,
    pub new_by_old_side: [u16; 2],
    pub new_by_layout: [u16; 4],
    pub food: u16,
    pub stayed_with_food: u16,
    pub left_trap: u16,
    pub net_energy: i16,
}

fn action_blind_choice(learner: &Learner, ties: [usize; 2]) -> (usize, usize) {
    // Bin zero holds the pooled counts. The command is irrelevant to the policy.
    let preferred = ties[0];
    let other = preferred ^ 1;
    let choose_other = learner.probe_value(other, 0) > learner.probe_value(preferred, 0);
    (preferred ^ usize::from(choose_other), ties[1])
}

fn assess(
    learner: &Learner,
    block: Block,
    convention: Convention,
    scenes: &[Scene; SCENES],
    blind: bool,
) -> Assay {
    let mut result = Assay::default();
    for (i, &scene) in scenes.iter().enumerate() {
        let (marker, command) = if blind {
            action_blind_choice(learner, scene.ties)
        } else {
            learner.choose(scene.ties)
        };
        // The primary score is already fixed when the probe response is delivered.
        let chose_new = u16::from(marker == block.new_marker());
        result.new_choices += chose_new;
        result.new_by_old_side[scene.side(block.old_marker)] += chose_new;
        result.new_by_layout[i % LAYOUTS.len()] += chose_new;

        let feedback = scene.feedback(convention, marker, command);
        let food = feedback.payout > 0;
        let decision_command = if blind { 0 } else { command };
        let stayed = learner.stay_value(marker, decision_command, feedback.pulse) > 0.0;
        result.food += u16::from(food);
        result.stayed_with_food += u16::from(stayed && food);
        result.left_trap += u16::from(!stayed && !food);
        result.net_energy += earned(feedback.payout, stayed);
    }
    result
}

#[derive(Default)]
pub struct Visits {
    // Ordered by marker, active command, pulse, then terminal bait (trap, food).
    pub counts: [u16; 16],
    pub first_new: Option<usize>,
}

impl Visits {
    fn record(&mut self, block: Block, bout: usize, probe: Probe) {
        let cell = probe.marker() * 8
            + probe.command * 4
            + probe.pulse() * 2
            + usize::from(probe.payout() > 0);
        self.counts[cell] += 1;
        if probe.marker() == block.new_marker() {
            self.first_new.get_or_insert(bout);
        }
    }
}

pub struct Snapshot {
    pub phase: Phase,
    pub bout: usize,
    pub visits: Visits,
    pub assays: [(Arm, Assay); 3],
    pub frozen_new: Option<Assay>,
}

/// Run one complete block with a single shared acquisition history.
/// The two callbacks export summaries and optional online audit events.
pub fn run_block(
    block: Block,
    mut snapshot: impl FnMut(Snapshot),
    mut trace: impl FnMut(Phase, usize, Probe),
) {
    let scenes = assay_scenes(block);
    let mut state = History::default();
    let mut streams = Streams::new(block.root);
    let mut visits = Visits::default();
    let initial = block.convention(Phase::Acquisition);
    for bout in 1..=ACQUISITION {
        let (scene, replay) = streams.next();
        let probe = probe_in_bout(&mut state, scene, initial, replay);
        visits.record(block, bout, probe);
        trace(Phase::Acquisition, bout, probe);
    }
    snapshot(Snapshot {
        phase: Phase::Acquisition,
        bout: 0,
        visits,
        assays: assays(&state, block, initial, &scenes),
        frozen_new: None,
    });
    let old_history = state;
    for phase in [Phase::Reversal, Phase::Sham] {
        let mut state = old_history.clone();
        let mut streams = streams.clone();
        let mut visits = Visits::default();
        let mut start = 0;
        let convention = block.convention(phase);
        for checkpoint in CHECKPOINTS.into_iter().skip(1) {
            for bout in (start + 1)..=checkpoint {
                let (scene, replay) = streams.next();
                let probe = probe_in_bout(&mut state, scene, convention, replay);
                visits.record(block, bout, probe);
                trace(phase, bout, probe);
            }
            start = checkpoint;
            let frozen_new = (checkpoint == FINAL_BOUT).then(|| {
                let mut learner = state.active.clone();
                let new = block.new_marker();
                learner.counts[new] = old_history.active.counts[new];
                assess(&learner, block, convention, &scenes, false)
            });
            snapshot(Snapshot {
                phase,
                bout: checkpoint,
                visits: Visits {
                    counts: std::mem::take(&mut visits.counts),
                    first_new: visits.first_new,
                },
                assays: assays(&state, block, convention, &scenes),
                frozen_new,
            });
        }
    }
}

fn assays(
    state: &History,
    block: Block,
    convention: Convention,
    scenes: &[Scene; SCENES],
) -> [(Arm, Assay); 3] {
    [
        (
            Arm::Active,
            assess(&state.active, block, convention, scenes, false),
        ),
        (
            Arm::Replay,
            assess(&state.replay, block, convention, scenes, false),
        ),
        (
            Arm::ActionBlind,
            assess(&state.action_blind, block, convention, scenes, true),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: Block = Block {
        root: 59_101,
        old_marker: 0,
        polarity: 1,
    };

    #[test]
    fn sample_balances_old_marker_and_polarity_on_distinct_roots() {
        let mut cells = [[0; 2]; 2];
        for (i, block) in blocks().enumerate() {
            assert_eq!(block.root, FIRST_ROOT + i as u64);
            cells[block.old_marker][block.polarity] += 1;
        }
        assert_eq!(cells, [[BLOCKS / 4; 2]; 2]);
    }

    #[test]
    fn replay_command_changes_only_the_replay_counts() {
        let mut streams = Streams::new(FIXTURE.root);
        let (scene, replay) = streams.next();
        let mut state = History::default();
        let mut other = state.clone();
        let convention = FIXTURE.convention(Phase::Acquisition);
        let probe = probe_in_bout(&mut state, scene, convention, replay);
        let partner = probe_in_bout(&mut other, scene, convention, replay ^ 1);
        assert_eq!(
            (probe.marker(), probe.command),
            (scene.ties[0], scene.ties[1])
        );
        assert_eq!(
            (probe.marker(), probe.command, probe.pulse(), probe.payout()),
            (
                partner.marker(),
                partner.command,
                partner.pulse(),
                partner.payout()
            )
        );
        assert_eq!(state.active.counts, other.active.counts);
        assert_eq!(state.action_blind.counts, other.action_blind.counts);
        assert_ne!(state.replay.counts, other.replay.counts);
        assert_eq!(
            state.replay.counts[probe.marker()][replay][probe.pulse()]
                [usize::from(probe.payout() > 0)],
            1
        );
        for marker in 0..2 {
            let before = scene.feedback(convention, marker, 0);
            let after = scene.feedback(convention, marker, 1);
            assert_eq!(before.payout, after.payout);
            assert_eq!(
                before.pulse ^ after.pulse,
                usize::from(marker == FIXTURE.old_marker)
            );
        }
    }

    #[test]
    fn branches_share_retained_history_and_world_even_when_choices_diverge() {
        let mut acquisition = 0;
        let mut reversal = Vec::new();
        let mut sham = Vec::new();
        let mut checkpoints = Vec::new();
        let mut history = History::default();
        run_block(
            FIXTURE,
            |s| checkpoints.push((s.phase, s.bout, s.visits.counts.iter().sum::<u16>())),
            |phase, bout, probe| match phase {
                Phase::Acquisition => {
                    acquisition += 1;
                    assert_eq!(
                        (probe.marker(), probe.command),
                        history.active.choose(probe.scene.ties)
                    );
                    history.active.observe(probe.command, probe.feedback);
                    history.replay.observe(probe.replay_command, probe.feedback);
                    history.action_blind.observe(0, probe.feedback);
                }
                Phase::Reversal => {
                    assert_eq!(bout, reversal.len() + 1);
                    reversal.push(probe);
                }
                Phase::Sham => {
                    assert_eq!(bout, sham.len() + 1);
                    sham.push(probe);
                }
            },
        );
        assert_eq!(acquisition, ACQUISITION);
        assert_eq!(reversal.len(), FINAL_BOUT);
        assert_eq!(sham.len(), FINAL_BOUT);
        assert_eq!(checkpoints[0], (Phase::Acquisition, 0, ACQUISITION as u16));
        for (i, (r, s)) in reversal.into_iter().zip(sham).enumerate() {
            assert_eq!(r.scene, s.scene);
            assert_eq!(r.replay_command, s.replay_command);
            assert_eq!(r.controlled_marker, FIXTURE.new_marker());
            assert_eq!(s.controlled_marker, FIXTURE.old_marker);
            if i == 0 {
                let expected = history.active.choose(r.scene.ties);
                assert_eq!((r.marker(), r.command), expected);
                assert_eq!((s.marker(), s.command), expected);
            }
        }
        for (i, times) in CHECKPOINTS.windows(2).enumerate() {
            assert_eq!(
                checkpoints[i + 1],
                (Phase::Reversal, times[1], (times[1] - times[0]) as u16)
            );
            assert_eq!(
                checkpoints[i + CHECKPOINTS.len()],
                (Phase::Sham, times[1], (times[1] - times[0]) as u16)
            );
        }
    }

    #[test]
    fn future_scene_and_replay_draw_are_independent_of_a_divergent_probe() {
        let mut streams = Streams::new(FIXTURE.root);
        let mut other_streams = streams.clone();
        let mut state = History::default();
        let mut other = History::default();
        state.active.counts[0][0][0][1] = 50;
        other.active.counts[1][0][0][1] = 50;
        let (scene, replay) = streams.next();
        let (other_scene, other_replay) = other_streams.next();
        let convention = FIXTURE.convention(Phase::Acquisition);
        let a = probe_in_bout(&mut state, scene, convention, replay);
        let b = probe_in_bout(&mut other, other_scene, convention, other_replay);
        assert_ne!(a.marker(), b.marker());
        assert_eq!(streams.next(), other_streams.next());
    }

    #[test]
    fn held_out_assays_cross_layout_side_and_bait_and_are_label_symmetric() {
        let block = FIXTURE;
        let mut state = History::default();
        let mut streams = Streams::new(block.root);
        let convention = block.convention(Phase::Acquisition);
        for _ in 0..ACQUISITION {
            let (scene, replay) = streams.next();
            probe_in_bout(&mut state, scene, convention, replay);
        }
        let scenes = assay_scenes(block);
        let mut combos = [[[[0; 2]; 2]; 2]; 4];
        for (i, scene) in scenes.iter().enumerate() {
            combos[i % 4][scene.side(block.old_marker)][usize::from(scene.sites[0].food)]
                [usize::from(scene.sites[1].food)] += 1;
        }
        assert_eq!(combos, [[[[1; 2]; 2]; 2]; 4]);
        assert!(
            LAYOUTS
                .iter()
                .flatten()
                .all(|p| !ACQUISITION_POSITIONS.contains(p))
        );

        let scores = assays(&state, block, convention, &scenes);
        let reversed_channel = assess(
            &state.active,
            block,
            block.convention(Phase::Reversal),
            &scenes,
            false,
        );
        assert_eq!(scores[0].1.new_choices, reversed_channel.new_choices);
        assert_eq!(scores, assays(&state, block, convention, &scenes));

        let mirrored = Block {
            old_marker: block.old_marker ^ 1,
            ..block
        };
        let mirrored_scenes = scenes.map(|mut scene| {
            scene.marker_on_left ^= 1;
            scene.ties[0] ^= 1;
            scene
        });
        state.active.counts.swap(0, 1);
        state.replay.counts.swap(0, 1);
        state.action_blind.counts.swap(0, 1);
        assert_eq!(
            scores,
            assays(
                &state,
                mirrored,
                mirrored.convention(Phase::Acquisition),
                &mirrored_scenes
            )
        );
    }
}
