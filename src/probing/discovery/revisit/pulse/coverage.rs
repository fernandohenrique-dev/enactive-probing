//! Stage 13. Scheduled sites are physical and independent of the greedy proposal.
use super::*;

pub const FIRST: u64 = 140_000;
pub fn blocks() -> impl Iterator<Item = Block> {
    let mut cells: Vec<_> = (0..BLOCKS).map(|i| i % 4).collect();
    shuffle(&mut cells, &mut SplitMix64(132013));
    cells.into_iter().enumerate().map(|(i, c)| Block {
        root: FIRST + i as u64,
        old_marker: c / 2,
        polarity: c % 2,
    })
}

pub fn run(block: Block, outputs: &mut [impl Recorder; 3]) {
    run_group(block, outputs);
}

pub(super) fn sites(root: u64) -> [usize; BUDGET] {
    let mut rng = SplitMix64(root ^ 0x7842_c6ba_e250_0931);
    let mut order = [0; BUDGET];
    for pair in order.chunks_exact_mut(2) {
        pair[0] = bit(&mut rng);
        pair[1] = pair[0] ^ 1;
    }
    order
}

fn underused([a, b]: [u32; 2], fair: usize) -> usize {
    if a == b { fair } else { usize::from(a > b) }
}

pub(super) fn scheduled(
    state: &mut State,
    scene: Scene,
    replay: usize,
    convention: Convention,
    marker: usize,
    fair: usize,
    balance: bool,
) -> Event {
    let learner = &state.learners.active;
    let proposal = learner.choose(scene.ties);
    let command = if balance {
        underused(
            learner.counts[marker].map(|x| x.iter().flatten().sum()),
            fair,
        )
    } else {
        fair
    };
    state.apply(
        scene,
        replay,
        convention,
        proposal,
        (marker, command),
        Trigger::Random,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Audit {
        rows: Vec<Snapshot>,
        events: Vec<Event>,
    }
    impl Recorder for Audit {
        fn snapshot(&mut self, row: Snapshot) {
            self.rows.push(row)
        }
        fn online(&mut self, _: Phase, _: usize, e: &Event) {
            self.events.push(Event {
                proposal: e.proposal,
                trigger: e.trigger,
                score: e.score,
                prediction: e.prediction,
                probe: e.probe,
            })
        }
    }
    #[test]
    fn verify_forks() {
        for i in 0..8 {
            let block = Block {
                root: 900001 + i,
                old_marker: (i as usize / 2) % 2,
                polarity: i as usize % 2,
            };
            let mut reference = Audit::default();
            super::super::run(block, &mut reference);
            let mut runs: [Audit; 3] = Default::default();
            run(block, &mut runs);
            let schedule = random_schedule(block);
            for (policy, a) in runs.iter().enumerate() {
                assert_eq!(a.rows.len(), 30);
                for (row, baseline) in a.rows.iter().zip(&reference.rows) {
                    if policy == 0 || row.time == 0 {
                        assert_eq!(row.counts, baseline.counts);
                        assert_eq!(row.free, baseline.free);
                        assert_eq!(row.scores, baseline.scores);
                    }
                }
                let mut initial = [[0; 2]; 2];
                for e in &a.events[..ACQUISITION] {
                    initial[e.probe.marker()][e.probe.command] += 1;
                }
                for (branch, events) in a.events[ACQUISITION..].chunks_exact(FINAL_BOUT).enumerate()
                {
                    let mut counts = initial;
                    let mut budget = [0; 2];
                    for (j, e) in events.iter().enumerate() {
                        let p = e.probe;
                        let other = reference.events[ACQUISITION + branch * FINAL_BOUT + j].probe;
                        assert_eq!(p.scene, other.scene);
                        assert_eq!(p.replay_command, other.replay_command);
                        let (at, fair) = schedule[j / WINDOW];
                        let m = p.marker();
                        if j % WINDOW + 1 == at {
                            assert_eq!(e.trigger, Trigger::Random);
                            budget[m] += 1;
                            if policy == 0 {
                                assert_ne!(m, e.proposal.0)
                            } else {
                                assert_eq!(m, sites(block.root)[j / WINDOW])
                            }
                            if policy == 2 && counts[m][0] != counts[m][1] {
                                assert!(counts[m][p.command] < counts[m][1 - p.command]);
                            } else {
                                assert_eq!(p.command, fair)
                            }
                        } else {
                            assert_eq!(e.trigger, Trigger::Ordinary);
                            assert_eq!((m, p.command), e.proposal);
                        }
                        counts[m][p.command] += 1;
                    }
                    assert_eq!(budget.iter().sum::<usize>(), 64);
                    if policy > 0 {
                        assert_eq!(budget, [32, 32])
                    }
                }
            }
        }
    }
}
