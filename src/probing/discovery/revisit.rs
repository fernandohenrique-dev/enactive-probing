//! Stage 11. The scheduler only sees the ordinary proposal and past prediction errors.
pub mod pulse;
use super::*;

pub const FIRST: u64 = 60_000;
const WINDOW: usize = 64;
pub const BUDGET: usize = FINAL_BOUT / WINDOW;

pub fn blocks() -> impl Iterator<Item = Block> {
    let mut cells: Vec<_> = (0..BLOCKS).map(|i| i % 4).collect();
    shuffle(&mut cells, &mut SplitMix64(112011));
    cells.into_iter().enumerate().map(|(i, cell)| Block {
        root: FIRST + i as u64,
        old_marker: cell / 2,
        polarity: cell % 2,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Policy {
    Baseline,
    Surprise,
    Random,
}
impl Policy {
    pub const ALL: [Self; 3] = [Self::Baseline, Self::Surprise, Self::Random];
    pub fn id(self) -> &'static str {
        match self {
            Self::Baseline => "baseline",
            Self::Surprise => "surprise",
            Self::Random => "random",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trigger {
    Ordinary,
    Alarm,
    Deadline,
    Random,
}

#[derive(Default, Clone)]
struct Errors {
    recent: [f64; 16],
    count: usize,
    sum: f64,
}
impl Errors {
    fn score(&self) -> Option<f64> {
        (self.count >= 16).then_some(self.sum / 16.0)
    }
    fn push(&mut self, loss: f64) {
        let slot = &mut self.recent[self.count % 16];
        self.sum += loss - *slot;
        *slot = loss;
        self.count += 1;
    }
}

fn trigger(policy: Policy, offset: usize, random_at: usize, score: Option<f64>) -> Trigger {
    match policy {
        Policy::Surprise if score.is_some_and(|s| s >= 0.20) => Trigger::Alarm,
        Policy::Surprise if offset == WINDOW => Trigger::Deadline,
        Policy::Random if offset == random_at => Trigger::Random,
        _ => Trigger::Ordinary,
    }
}

#[derive(Clone, Default)]
struct State {
    learners: History,
    errors: [Errors; 2],
}

pub struct Event {
    pub proposal: (usize, usize),
    pub trigger: Trigger,
    pub score: Option<f64>,
    pub prediction: f64,
    pub probe: Probe,
}

impl State {
    fn step(
        &mut self,
        scene: Scene,
        replay: usize,
        convention: Convention,
        schedule: Option<(Policy, usize, usize, usize)>,
    ) -> Event {
        let proposal = self.learners.active.choose(scene.ties);
        let score = self.errors[proposal.0].score();
        let mut reason = Trigger::Ordinary;
        let mut choice = proposal;
        if let Some((policy, offset, random_at, command)) = schedule {
            reason = trigger(policy, offset, random_at, score);
            if reason != Trigger::Ordinary {
                choice = (proposal.0 ^ 1, command);
            }
        }
        self.apply(scene, replay, convention, proposal, choice, reason)
    }

    fn apply(
        &mut self,
        scene: Scene,
        replay: usize,
        convention: Convention,
        proposal: (usize, usize),
        choice: (usize, usize),
        reason: Trigger,
    ) -> Event {
        let score = self.errors[proposal.0].score();
        // Save both pulse predictions before observing the outcome.
        let predictions = self.learners.active.counts[choice.0][choice.1]
            .map(|[harm, food]| f64::from(food + 1) / f64::from(food + harm + 2));
        let probe = execute(&mut self.learners, scene, convention, replay, choice);
        let prediction = predictions[probe.pulse()];
        let outcome = f64::from(u8::from(probe.payout() > 0));
        self.errors[choice.0].push((outcome - prediction).powi(2));
        Event {
            proposal,
            trigger: reason,
            score,
            prediction,
            probe,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Redirect {
    pub bout: usize,
    pub reason: Trigger,
    pub marker: usize,
    pub command: usize,
    pub returns: usize,
}

pub struct ResultRow {
    pub policy: Policy,
    pub phase: Phase,
    pub scores: [[Assay; 3]; 8],
    pub redirects: Vec<Redirect>,
    pub first_new: Option<usize>,
    pub first_ordinary: Option<usize>,
    pub tail_new: usize,
    pub tail_ordinary: usize,
    pub restored: u16,
}

impl ResultRow {
    pub fn switched(&self, arm: usize) -> bool {
        self.scores[0][arm].new_choices < 16
            && self.first_new.is_some()
            && self.scores[7][arm].new_choices > 16
    }
    fn record(&mut self, block: Block, bout: usize, event: &Event) {
        let marker = event.probe.marker();
        let new = marker == block.new_marker();
        if new {
            self.first_new.get_or_insert(bout);
        }
        if event.trigger != Trigger::Ordinary {
            self.redirects.push(Redirect {
                bout,
                reason: event.trigger,
                marker,
                command: event.probe.command,
                returns: 0,
            });
            return;
        }
        if new {
            self.first_ordinary.get_or_insert(bout);
        }
        if bout > FINAL_BOUT - 512 {
            self.tail_ordinary += 1;
            self.tail_new += usize::from(new);
        }
        if let Some(last) = self.redirects.last_mut() {
            last.returns += usize::from(marker == last.marker);
        }
    }
}

fn random_schedule(block: Block) -> [(usize, usize); BUDGET] {
    let mut rng = SplitMix64(block.root ^ 0x67bf_1b27_a1ce_0362);
    let schedule: [_; BUDGET] =
        std::array::from_fn(|_| (1 + (rng.next() % 64) as usize, bit(&mut rng)));
    schedule
}

pub fn run(
    block: Block,
    mut record: impl FnMut(ResultRow),
    mut trace: impl FnMut(Policy, Phase, usize, Event),
) {
    let mut streams = Streams::new(block.root);
    let mut initial = State::default();
    let scenes = assay_scenes(block);
    let original = block.convention(Phase::Acquisition);
    for bout in 1..=ACQUISITION {
        let (scene, replay) = streams.next();
        let event = initial.step(scene, replay, original, None);
        trace(Policy::Baseline, Phase::Acquisition, bout, event);
    }
    let pre = assays(&initial.learners, block, original, &scenes).map(|(_, score)| score);
    let schedule = random_schedule(block);
    for policy in Policy::ALL {
        for phase in [Phase::Reversal, Phase::Sham] {
            let mut state = initial.clone();
            let mut draws = streams.clone();
            let convention = block.convention(phase);
            let mut row = ResultRow {
                policy,
                phase,
                scores: [pre; 8],
                redirects: Vec::with_capacity(BUDGET),
                first_new: None,
                first_ordinary: None,
                tail_new: 0,
                tail_ordinary: 0,
                restored: 0,
            };
            let mut checkpoint = 1;
            for (window, &(random_at, command)) in schedule.iter().enumerate() {
                let mut available = policy != Policy::Baseline;
                for offset in 1..=WINDOW {
                    let bout = window * WINDOW + offset;
                    let (scene, replay) = draws.next();
                    let event = state.step(
                        scene,
                        replay,
                        convention,
                        available.then_some((policy, offset, random_at, command)),
                    );
                    available &= event.trigger == Trigger::Ordinary;
                    row.record(block, bout, &event);
                    trace(policy, phase, bout, event);
                }
                if (window + 1) * WINDOW == CHECKPOINTS[checkpoint] {
                    row.scores[checkpoint] =
                        assays(&state.learners, block, convention, &scenes).map(|(_, score)| score);
                    checkpoint += 1;
                }
            }
            assert_eq!(
                row.redirects.len(),
                if policy == Policy::Baseline {
                    0
                } else {
                    BUDGET
                }
            );
            let new = block.new_marker();
            state.learners.active.counts[new] = initial.learners.active.counts[new];
            row.restored =
                assess(&state.learners.active, block, convention, &scenes, false).new_choices;
            record(row);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alarm_precedes_deadline_and_requires_sixteen_past_errors() {
        let mut errors = Errors::default();
        for _ in 0..15 {
            errors.push(0.25);
        }
        assert_eq!(
            trigger(Policy::Surprise, 1, 1, errors.score()),
            Trigger::Ordinary
        );
        errors.push(0.25);
        assert_eq!(
            trigger(Policy::Surprise, 64, 1, errors.score()),
            Trigger::Alarm
        );
        for _ in 0..16 {
            errors.push(0.0);
        }
        assert_eq!(
            trigger(Policy::Surprise, 64, 1, errors.score()),
            Trigger::Deadline
        );
    }
    #[test]
    fn matched_windows_and_original_stage_ten_trajectory() {
        let block = Block {
            root: 101_001,
            old_marker: 1,
            polarity: 0,
        };
        let mut reference = Vec::new();
        let mut worlds = Vec::new();
        run_block(
            block,
            |s| reference.push(s.assays.map(|(_, a)| a)),
            |_, _, p| worlds.push((p.world(), p.replay_command, p.marker(), p.command)),
        );
        let mut rows = Vec::new();
        run(
            block,
            |row| rows.push(row),
            |policy, phase, bout, event| {
                let index = match phase {
                    Phase::Acquisition => 0,
                    Phase::Reversal => 512,
                    Phase::Sham => 4608,
                } + bout
                    - 1;
                let (world, replay, marker, command) = worlds[index];
                assert_eq!(
                    (world, replay),
                    (event.probe.world(), event.probe.replay_command)
                );
                if policy == Policy::Baseline {
                    assert_eq!(
                        (marker, command),
                        (event.probe.marker(), event.probe.command)
                    );
                }
                assert_eq!(
                    event.proposal.0 != event.probe.marker(),
                    event.trigger != Trigger::Ordinary
                );
            },
        );
        for (i, row) in rows.iter().enumerate() {
            assert_eq!(row.scores[0], reference[0]);
            if i < 2 {
                assert_eq!(row.scores[1..], reference[1 + i * 7..8 + i * 7]);
                continue;
            }
            assert_eq!(row.redirects.len(), 64);
            for (j, r) in row.redirects.iter().enumerate() {
                assert_eq!((r.bout - 1) / 64, j);
                assert_eq!(r.command, rows[2].redirects[j].command);
                if i >= 4 {
                    assert_eq!(r.bout, rows[4].redirects[j].bout);
                }
            }
        }
    }
}
