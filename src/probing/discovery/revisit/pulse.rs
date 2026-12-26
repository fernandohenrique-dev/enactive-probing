//! Stage 12. Matched command probes and read-only interventions on the lookup label.
pub mod coverage;
pub mod viability;
use super::*;

pub const FIRST: u64 = 100_000;
pub const ARMS: [&str; 5] = ["active", "shuffled", "replay", "blind", "copy"];
pub const READS: [&str; 9] = [
    "active",
    "active_inv",
    "shuffled",
    "shuffled_inv",
    "replay",
    "replay_inv",
    "blind",
    "copy",
    "copy_inv",
];

pub fn blocks() -> impl Iterator<Item = Block> {
    let mut cells: Vec<_> = (0..BLOCKS).map(|i| i % 4).collect();
    shuffle(&mut cells, &mut SplitMix64(122012));
    cells.into_iter().enumerate().map(|(i, c)| Block {
        root: FIRST + i as u64,
        old_marker: c / 2,
        polarity: c % 2,
    })
}

#[derive(Default, Clone)]
struct Permuted {
    learner: Learner,
    changed: [usize; 2],
}
impl Permuted {
    fn add_prefix(&mut self, block: Block, time: usize, log: &[Probe]) {
        for marker in 0..2 {
            let rows = log.iter().filter(|p| p.marker() == marker);
            let mut labels: Vec<_> = rows.clone().map(|p| p.command).collect();
            // Disjoint bit fields keep streams paired across branches and label swaps.
            let key =
                block.root | ((time as u64) << 20) | (((marker ^ block.old_marker) as u64) << 40);
            shuffle(&mut labels, &mut SplitMix64(key ^ 0x6134_f5bc_4f7a_b181));
            for (row, label) in rows.zip(labels) {
                self.changed[marker] += usize::from(label != row.command);
                self.learner.observe(label, row.feedback);
            }
        }
    }
}

#[derive(Default, Clone)]
struct Donor {
    state: State,
    copy: Learner,
}
impl Donor {
    fn observe(&mut self, event: &Event) {
        let p = event.probe;
        self.copy.observe(
            p.command,
            Feedback {
                marker: p.marker(),
                pulse: p.pulse(),
                payout: p.payout(),
            },
        );
        assert_eq!(
            self.copy.counts, self.state.learners.active.counts,
            "labelled observer diverged"
        );
    }
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Score {
    pub stay: [u8; 2],
    pub leave: [u8; 2],
    pub different: u8,
    pub same_correct: u8,
    pub fixed_correct: u8,
}
impl Score {
    pub fn correct(self) -> u8 {
        self.stay.iter().chain(&self.leave).sum()
    }
}

pub struct Snapshot {
    pub phase: Phase,
    pub time: usize,
    pub marker: usize,
    pub changed: usize,
    pub counts: [[[[u32; 2]; 2]; 2]; 5],
    pub free: [Assay; 5],
    pub scores: [Score; 9],
}

pub struct Case {
    pub phase: Phase,
    pub time: usize,
    pub marker: usize,
    pub scene: usize,
    pub position: usize,
    pub food: bool,
    pub command: usize,
    pub pulse: usize,
    pub flip: usize,
    pub shadow: usize,
    pub stayed: [bool; 9],
}

pub trait Recorder {
    fn online(&mut self, _phase: Phase, _bout: usize, _event: &Event) {}
    fn matched(&mut self, _case: Case) {}
    fn snapshot(&mut self, row: Snapshot);
}

fn decisions(tables: [&Learner; 5], marker: usize, command: usize, pulse: usize) -> [bool; 9] {
    let read = |arm: usize, c| tables[arm].stay_value(marker, c, pulse) > 0.0;
    let mut result = [false; 9];
    for (index, arm) in [(0, 0), (2, 1), (4, 2), (7, 4)] {
        result[index] = read(arm, command);
        result[index + 1] = read(arm, command ^ 1);
    }
    result[6] = read(3, 0);
    assert_eq!(result[..2], result[7..]);
    result
}

struct TestBank {
    block: Block,
    scenes: [Scene; SCENES],
}

impl TestBank {
    fn snapshot(
        &self,
        phase: Phase,
        time: usize,
        donor: &Donor,
        permuted: &Permuted,
        out: &mut impl Recorder,
    ) {
        let h = &donor.state.learners;
        let tables = [
            &h.active,
            &permuted.learner,
            &h.replay,
            &h.action_blind,
            &donor.copy,
        ];
        let convention = self.block.convention(phase);
        let free = std::array::from_fn(|i| {
            assess(tables[i], self.block, convention, &self.scenes, i == 3)
        });
        assert_eq!(free[0], free[4]);
        for marker in [self.block.old_marker, self.block.new_marker()] {
            let counts = tables.map(|l| l.counts[marker]);
            for (active, shuffled) in counts[0].iter().zip(&counts[1]) {
                assert_eq!(
                    active.iter().flatten().sum::<u32>(),
                    shuffled.iter().flatten().sum::<u32>()
                );
            }
            let mut scores = [Score::default(); 9];
            // Each quartet holds layout, old side and other-site bait fixed.
            for (i, &scene) in self.scenes.iter().enumerate() {
                let side = scene.side(marker);
                let food_bit = 8 << side;
                if i & food_bit != 0 {
                    continue;
                }
                let mut answers = [[[false; 9]; 2]; 2];
                let mut pulses = [[0; 2]; 2];
                for food in 0..2 {
                    let index = i | (food * food_bit);
                    let mut paired = self.scenes[index];
                    paired.sites[side].flip = scene.sites[side].flip;
                    for command in 0..2 {
                        let pulse = paired.feedback(convention, marker, command).pulse;
                        pulses[food][command] = pulse;
                        let stayed = decisions(tables, marker, command, pulse);
                        answers[food][command] = stayed;
                        for (score, stay) in scores.iter_mut().zip(stayed) {
                            if food == 1 {
                                score.stay[command] += u8::from(stay);
                            } else {
                                score.leave[command] += u8::from(!stay);
                            }
                        }
                        out.matched(Case {
                            phase,
                            time,
                            marker,
                            scene: index,
                            position: LAYOUTS[i % 4][side],
                            food: food == 1,
                            command,
                            pulse,
                            flip: paired.sites[side].flip,
                            shadow: paired.sites[side].shadow,
                            stayed,
                        });
                    }
                }
                let controlled = marker == convention.informative;
                for command in 0..2 {
                    assert_eq!(
                        pulses[command][0] ^ pulses[command][1],
                        usize::from(controlled)
                    );
                    if controlled {
                        assert_eq!(pulses[0][command], pulses[1][command ^ 1]);
                    }
                    for (j, score) in scores.iter_mut().enumerate() {
                        let trap = answers[0][command][j];
                        let food = answers[1][command ^ 1][j];
                        score.fixed_correct += u8::from(!trap && answers[1][command][j]);
                        if controlled {
                            score.different += u8::from(trap != food);
                            score.same_correct += u8::from(!trap && food);
                        }
                    }
                }
            }
            if marker == convention.informative {
                assert_eq!(scores[6].correct(), 32);
            }
            out.snapshot(Snapshot {
                phase,
                time,
                marker,
                changed: permuted.changed[marker],
                counts,
                free,
                scores,
            });
        }
    }
}

pub fn run(block: Block, out: &mut impl Recorder) {
    run_group(block, std::slice::from_mut(out));
}

// A single Stage 12 donor or the three Stage 13 forks in R, S, C order.
fn run_group(block: Block, outputs: &mut [impl Recorder]) {
    let bank = TestBank {
        block,
        scenes: assay_scenes(block),
    };
    let mut streams = Streams::new(block.root);
    let mut initial = Donor::default();
    let mut log = Vec::with_capacity(FINAL_BOUT);
    let phase = Phase::Acquisition;
    for bout in 1..=ACQUISITION {
        let (scene, replay) = streams.next();
        let event = initial
            .state
            .step(scene, replay, block.convention(phase), None);
        initial.observe(&event);
        log.push(event.probe);
        for out in outputs.iter_mut() {
            out.online(phase, bout, &event);
        }
    }
    let mut pre = Permuted::default();
    pre.add_prefix(block, 0, &log);
    let schedule = random_schedule(block);
    let sites = coverage::sites(block.root);
    for (index, out) in outputs.iter_mut().enumerate() {
        bank.snapshot(phase, 0, &initial, &pre, out);
        for phase in [Phase::Reversal, Phase::Sham] {
            let mut donor = initial.clone();
            let mut draws = streams.clone();
            log.clear();
            let mut checkpoint = 1;
            for (window, &(random_at, command)) in schedule.iter().enumerate() {
                for offset in 1..=WINDOW {
                    let bout = window * WINDOW + offset;
                    let (scene, replay) = draws.next();
                    let event = if index != 0 && offset == random_at {
                        coverage::scheduled(
                            &mut donor.state,
                            scene,
                            replay,
                            block.convention(phase),
                            sites[window],
                            command,
                            index == 2,
                        )
                    } else {
                        donor.state.step(
                            scene,
                            replay,
                            block.convention(phase),
                            Some((Policy::Random, offset, random_at, command)),
                        )
                    };
                    donor.observe(&event);
                    log.push(event.probe);
                    out.online(phase, bout, &event);
                }
                let time = log.len();
                if time == CHECKPOINTS[checkpoint] {
                    let mut permuted = pre.clone();
                    permuted.add_prefix(block, time, &log);
                    bank.snapshot(phase, time, &donor, &permuted, out);
                    checkpoint += 1;
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Audit {
        rows: Vec<Snapshot>,
        cases: usize,
        log: Vec<(usize, usize, usize)>,
    }
    impl Recorder for Audit {
        fn snapshot(&mut self, row: Snapshot) {
            self.rows.push(row);
        }
        fn matched(&mut self, c: Case) {
            assert_eq!(c.stayed[..2], c.stayed[7..]);
            self.cases += 1;
        }
        fn online(&mut self, _: Phase, _: usize, e: &Event) {
            self.log
                .push((e.probe.marker(), e.probe.command, e.probe.pulse()));
        }
    }
    #[test]
    fn matched_fixture_reproduces_random_history_and_frozen_assays() {
        let block = Block {
            root: 150001,
            old_marker: 1,
            polarity: 0,
        };
        let mut audit = Audit::default();
        run(block, &mut audit);
        assert_eq!(audit.cases, 15 * 128);
        assert_eq!(audit.rows.len(), 30);
        let mut log = Vec::new();
        super::super::run(
            block,
            |row| {
                if row.policy != Policy::Random {
                    return;
                }
                for (i, t) in CHECKPOINTS.into_iter().enumerate() {
                    let snap = audit
                        .rows
                        .iter()
                        .find(|r| r.time == t && (t == 0 || r.phase == row.phase))
                        .unwrap();
                    assert_eq!([snap.free[0], snap.free[2], snap.free[3]], row.scores[i]);
                }
            },
            |policy, phase, _, e| {
                if phase == Phase::Acquisition || policy == Policy::Random {
                    log.push((e.probe.marker(), e.probe.command, e.probe.pulse()));
                }
            },
        );
        assert_eq!(log, audit.log);
    }

    #[test]
    fn empty_cells_leave_and_relabelling_preserves_scores() {
        let mut h = Donor::default();
        let mut perm = Permuted::default();
        let mut snapshots = Vec::new();
        for old_marker in 0..2 {
            for learner in [&mut h.state.learners.active, &mut h.copy, &mut perm.learner] {
                learner.counts[old_marker][0][1][1] = 5;
            }
            let block = Block {
                root: 150002,
                old_marker,
                polarity: 1,
            };
            let bank = TestBank {
                block,
                scenes: assay_scenes(block),
            };
            let mut audit = Audit::default();
            bank.snapshot(Phase::Acquisition, 0, &h, &perm, &mut audit);
            assert_eq!(audit.rows[0].scores[0].stay[1], 0);
            assert_eq!(audit.rows[0].scores[0].leave[1], 16);
            snapshots.push(audit.rows[0].scores);
            h = Donor::default();
            perm = Permuted::default();
        }
        assert_eq!(snapshots[0], snapshots[1]);
    }
}
