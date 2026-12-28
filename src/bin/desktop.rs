use std::{
    num::NonZeroUsize,
    sync::mpsc::{self, Receiver, TryRecvError},
};

use eframe::egui::{self, Color32, DragValue, RichText};
use embodied_mind_rust::{
    BaitTiming, Episode, FIXED_DWELL_TICKS, MAX_TICKS, Pair, Policy, SWEEP_MAX_DWELL, Scenario,
    run_episode, run_fixed_dwell_episode, run_fixed_dwell_pair, run_pair,
};

use embodied_mind_rust::probing;

const INK: Color32 = Color32::from_rgb(24, 49, 47);
const TEAL: Color32 = Color32::from_rgb(24, 105, 90);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Reactive,
    FixedDwell,
    Sweep,
    ShiftedSweep,
    IsolatedTiming,
    Validation,
    ActiveProbing,
    ProbeHistory,
    ContingencyReversal,
    SelfDirectedReversal,
    Revisit,
    Pulse,
    Coverage,
    Viability,
    Trajectory,
    Attribution,
    Maintenance,
}

#[derive(Clone, Copy)]
struct Config {
    stage: Stage,
    isolated_timing: BaitTiming,
    seed: u64,
    seeds: usize,
    ticks: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            stage: Stage::ContingencyReversal,
            isolated_timing: BaitTiming::NutrientDelay,
            seed: probing::FIRST_TRANSFER_SEED,
            seeds: probing::DEFAULT_SEED_PAIRS,
            ticks: 120,
        }
    }
}

struct Row {
    seed: u64,
    pair: Pair,
    common: Pair,
}

struct Study {
    config: Config,
    rows: Vec<Row>,
}

impl Config {
    fn seeds(&self) -> Result<std::ops::RangeInclusive<u64>, &'static str> {
        let last = self
            .seed
            .checked_add(self.seeds as u64 - 1)
            .ok_or("The seed sequence exceeds the maximum 64-bit unsigned integer.")?;
        Ok(self.seed..=last)
    }
}

impl Study {
    fn run(config: Config) -> Result<Self, &'static str> {
        let compare = if config.stage == Stage::FixedDwell {
            run_fixed_dwell_pair
        } else {
            run_pair
        };
        let mut rows = Vec::with_capacity(config.seeds);
        for seed in config.seeds()? {
            let scenario = Scenario::new(seed, config.ticks)?;
            let pair = compare(&scenario);
            let common_ticks = pair.reactive.ticks_alive.min(pair.reactive_m4.ticks_alive);
            let common = if common_ticks == config.ticks {
                pair.clone()
            } else {
                compare(&Scenario::new(seed, common_ticks)?)
            };
            rows.push(Row { seed, pair, common });
        }
        Ok(Self { config, rows })
    }

    fn means(&self, pair: impl Fn(&Row) -> &Pair, metric: impl Fn(&Episode) -> f64) -> (f64, f64) {
        let (a, b) = self.rows.iter().map(pair).fold((0.0, 0.0), |(a, b), pair| {
            (a + metric(&pair.reactive), b + metric(&pair.reactive_m4))
        });
        let count = self.rows.len() as f64;
        (a / count, b / count)
    }
}

#[derive(Default)]
struct Rates {
    trap: f64,
    early: f64,
}

impl Rates {
    fn add(&mut self, episode: &Episode) {
        self.trap += trap_share(episode);
        self.early += early_rate(episode);
    }
}

struct Sweep {
    config: Config,
    timing: BaitTiming,
    m4: Rates,
    controls: [Rates; SWEEP_MAX_DWELL],
}

impl Sweep {
    fn run(config: Config) -> Result<Self, &'static str> {
        let timing = match config.stage {
            Stage::ShiftedSweep => BaitTiming::Shifted,
            Stage::IsolatedTiming => config.isolated_timing,
            _ => BaitTiming::Original,
        };
        Self::run_at(config, timing)
    }

    fn run_at(config: Config, timing: BaitTiming) -> Result<Self, &'static str> {
        let mut m4 = Rates::default();
        let mut controls = std::array::from_fn(|_| Rates::default());
        for seed in config.seeds()? {
            let scenario = Scenario::with_timing(seed, config.ticks, timing)?;
            m4.add(&run_episode(&scenario, Policy::ReactiveM4));
            for (index, control) in controls.iter_mut().enumerate() {
                let dwell = NonZeroUsize::new(index + 1).unwrap();
                control.add(&run_fixed_dwell_episode(&scenario, dwell));
            }
        }
        Ok(Self {
            config,
            timing,
            m4,
            controls,
        })
    }

    fn show(&self, ui: &mut egui::Ui) {
        let seeds = self
            .config
            .seeds()
            .expect("validated before running the sweep");
        let count = self.config.seeds as f64;
        let heading = match self.config.stage {
            Stage::Validation => "Stage 6 results",
            Stage::ShiftedSweep => "Stage 4 results",
            Stage::IsolatedTiming => match self.config.isolated_timing {
                BaitTiming::EarlierTrapDamage => "Stage 5 · Earlier trap damage only",
                _ => "Stage 5 · Nutrient delay only",
            },
            _ => "Stage 3 results",
        };
        ui.heading(RichText::new(heading).color(TEAL));
        match self.config.stage {
            Stage::ShiftedSweep => {
                ui.label(
                    "First nutrient payouts: 3 ticks later. Trap damage increases 2 ticks earlier.",
                );
            }
            Stage::IsolatedTiming => {
                let timing_note = match self.config.isolated_timing {
                    BaitTiming::EarlierTrapDamage => {
                        "Higher trap damage starts 2 ticks earlier. Nutrient payouts use the original timing."
                    }
                    _ => {
                        "First nutrient payouts occur 3 ticks later. Trap damage uses the original timing."
                    }
                };
                ui.label(timing_note);
            }
            Stage::Validation => {
                ui.label(match self.timing {
                    BaitTiming::Original => "Original nutrient and trap timing.",
                    BaitTiming::NutrientDelay => "First nutrient payouts occur 3 ticks later.",
                    BaitTiming::EarlierTrapDamage => "Higher trap damage starts 2 ticks earlier.",
                    BaitTiming::Shifted => "First nutrient payouts: 3 ticks later. Higher trap damage: 2 ticks earlier.",
                });
            }
            _ => {}
        }
        ui.label(format!(
            "{} pairs per setting  ·  Seeds {}–{}  ·  {} ticks per episode",
            self.config.seeds,
            seeds.start(),
            seeds.end(),
            self.config.ticks
        ));
        ui.label("Rates per 100 ticks alive. Deltas are M4 minus the timer.");
        ui.add_space(6.0);
        egui::Grid::new("sweep")
            .striped(true)
            .spacing([22.0, 8.0])
            .show(ui, |ui| {
                for label in [
                    "Policy / dwell (ticks)",
                    "Trap ticks",
                    "Early departures",
                    "Δ trap ticks",
                    "Δ departures",
                ] {
                    ui.strong(label);
                }
                ui.end_row();
                ui.strong("Reactive + M4");
                ui.monospace(number(self.m4.trap / count));
                ui.monospace(number(self.m4.early / count));
                ui.label("—");
                ui.label("—");
                ui.end_row();
                for (index, control) in self.controls.iter().enumerate() {
                    ui.label(format!("Timer · {}", index + 1));
                    ui.monospace(number(control.trap / count));
                    ui.monospace(number(control.early / count));
                    ui.monospace(signed((self.m4.trap - control.trap) / count));
                    ui.monospace(signed((self.m4.early - control.early) / count));
                    ui.end_row();
                }
            });
    }
}

#[derive(Default)]
struct ProbeCounts {
    informative: usize,
    food: usize,
    stayed_on_food: usize,
    traps: usize,
    left_trap: usize,
    net_energy: i32,
}

impl ProbeCounts {
    fn record(&mut self, trial: &probing::Trial) {
        self.informative += usize::from(trial.probed_informative());
        if trial.food {
            self.food += 1;
            self.stayed_on_food += usize::from(trial.stayed);
        } else {
            self.traps += 1;
            self.left_trap += usize::from(!trial.stayed);
        }
        self.net_energy += i32::from(trial.net_energy);
    }

    fn rates(&self) -> [f64; 5] {
        let bouts = (self.food + self.traps) as f64;
        let stay = 100.0 * self.stayed_on_food as f64 / self.food as f64;
        let leave = 100.0 * self.left_trap as f64 / self.traps as f64;
        [
            100.0 * self.informative as f64 / bouts,
            (stay + leave) / 2.0,
            stay,
            leave,
            f64::from(self.net_energy) / bouts,
        ]
    }
}

struct ProbeStudy {
    config: probing::Config,
    means: [[f64; 5]; 3],
}

impl ProbeStudy {
    fn run(config: probing::Config) -> Result<Self, &'static str> {
        config.validate()?;
        let mut counts: Vec<[ProbeCounts; 3]> = (0..config.seed_pairs)
            .map(|_| std::array::from_fn(|_| ProbeCounts::default()))
            .collect();
        probing::run(config, |trial| {
            let index = (trial.transfer_seed - config.first_transfer_seed) as usize;
            let arm = match trial.arm {
                probing::Arm::Active => 0,
                probing::Arm::Replay => 1,
                probing::Arm::M4 => 2,
            };
            counts[index][arm].record(&trial);
        })?;
        let mut means = [[0.0; 5]; 3];
        for pair in counts {
            for (total, arm) in means.iter_mut().zip(pair) {
                for (value, rate) in total.iter_mut().zip(arm.rates()) {
                    *value += rate;
                }
            }
        }
        for value in means.iter_mut().flatten() {
            *value /= config.seed_pairs as f64;
        }
        Ok(Self { config, means })
    }

    fn show(&self, ui: &mut egui::Ui) {
        ui.heading(RichText::new("Stage 7 · Active probing").color(TEAL));
        ui.label(format!(
            "{} seed pairs  ·  Transfer seeds {}–{}  ·  {} bouts per pair",
            self.config.seed_pairs,
            self.config.first_transfer_seed,
            self.config.first_transfer_seed + (self.config.seed_pairs - 1) as u64,
            probing::TRANSFER_BOUTS,
        ));
        ui.label("New positions. Learning is frozen, and decisions are scored before feedback.");
        ui.add_space(10.0);
        egui::Grid::new("active_probing")
            .striped(true)
            .spacing([22.0, 8.0])
            .show(ui, |ui| {
                for label in ["Mean per seed", "Active", "Yoked replay", "M4"] {
                    ui.strong(label);
                }
                ui.end_row();
                for (metric, label) in [
                    "First probe at informative site (%)",
                    "Balanced stay-or-leave accuracy (%)",
                    "Stay given food (%)",
                    "Leave given trap (%)",
                    "Net energy per bout",
                ]
                .into_iter()
                .enumerate()
                {
                    ui.label(label);
                    for arm in self.means {
                        ui.monospace(number(arm[metric]));
                    }
                    ui.end_row();
                }
            });
        ui.small("Net energy includes the 2-unit probe cost.");
    }
}

struct HistoryStudy {
    // Marker assignment, arm, then first-probe rate and balanced accuracy.
    means: [[[f64; 2]; 2]; 2],
}

impl HistoryStudy {
    fn run() -> Self {
        use probing::history::{FIRST_TRANSFER_SEED, SEED_PAIRS};

        let mut counts: Vec<[ProbeCounts; 2]> = (0..SEED_PAIRS)
            .map(|_| std::array::from_fn(|_| ProbeCounts::default()))
            .collect();
        let mut markers = [0; SEED_PAIRS];
        probing::history::run(|trial| {
            let seed_index = (trial.transfer_seed - FIRST_TRANSFER_SEED) as usize;
            let arm = usize::from(trial.arm == probing::Arm::Replay);
            markers[seed_index] = trial.informative_marker;
            counts[seed_index][arm].record(&trial);
        });
        let mut means = [[[0.0; 2]; 2]; 2];
        for (pair, marker) in counts.into_iter().zip(markers) {
            for (arm, tally) in pair.into_iter().enumerate() {
                let [first_probe, accuracy, ..] = tally.rates();
                means[marker][arm][0] += first_probe / (SEED_PAIRS / 2) as f64;
                means[marker][arm][1] += accuracy / (SEED_PAIRS / 2) as f64;
            }
        }
        Self { means }
    }

    fn pooled(&self, arm: usize, metric: usize) -> f64 {
        (self.means[0][arm][metric] + self.means[1][arm][metric]) / 2.0
    }

    fn show(&self, ui: &mut egui::Ui) {
        ui.heading(RichText::new("Stage 8 · History of control").color(TEAL));
        ui.label("512 seed pairs · Transfer seeds 7000–7511 · 64 bouts per arm per pair");
        ui.label("First-probe choices are scored against the informative marker in that agent’s history.");
        ui.add_space(10.0);
        egui::Grid::new("probe_history")
            .striped(true)
            .spacing([22.0, 8.0])
            .show(ui, |ui| {
                for label in ["Mean per seed", "Active", "Yoked replay", "Difference (pp)"] {
                    ui.strong(label);
                }
                ui.end_row();
                for (label, active, replay) in [
                    (
                        "First probe at informative site (%)",
                        self.pooled(0, 0),
                        self.pooled(1, 0),
                    ),
                    (
                        "  A informative · 256 pairs",
                        self.means[0][0][0],
                        self.means[0][1][0],
                    ),
                    (
                        "  B informative · 256 pairs",
                        self.means[1][0][0],
                        self.means[1][1][0],
                    ),
                    (
                        "Balanced stay-or-leave accuracy (%)",
                        self.pooled(0, 1),
                        self.pooled(1, 1),
                    ),
                ] {
                    ui.label(label);
                    ui.monospace(number(active));
                    ui.monospace(number(replay));
                    ui.monospace(signed(active - replay));
                    ui.end_row();
                }
            });
        ui.small("The Stage 8 report contains the paired intervals and approval-criterion checks.");
    }
}

struct ReversalStudy {
    // Condition, arm, and checkpoint. Each pair supplies 32 bouts per cell.
    rates: [[[f64; 5]; 2]; 2],
}

impl ReversalStudy {
    fn run() -> Self {
        use probing::reversal::{ASSAY_BOUTS, CHECKPOINTS, Condition, SEED_PAIRS};
        let mut choices = [[[0usize; 5]; 2]; 2];
        probing::reversal::run(|row| {
            let condition = usize::from(row.design.condition == Condition::Sham);
            let arm = usize::from(row.arm == probing::Arm::Replay);
            let checkpoint = CHECKPOINTS
                .iter()
                .position(|&t| t == row.checkpoint)
                .expect("the runner emits the approved checkpoints");
            choices[condition][arm][checkpoint] += usize::from(row.chose_new_marker());
        });
        let bouts = (SEED_PAIRS / 2 * ASSAY_BOUTS) as f64;
        Self {
            rates: choices.map(|arms| arms.map(|times| times.map(|n| 100.0 * n as f64 / bouts))),
        }
    }

    fn show(&self, ui: &mut egui::Ui) {
        ui.heading(RichText::new("Stage 9 · Contingency reversal").color(TEAL));
        ui.label("2,048 active–replay pairs · 512 per direction and condition");
        ui.label("First probes at the new marker (%) across read-only checkpoints.");
        ui.add_space(10.0);
        egui::Grid::new("contingency_reversal")
            .striped(true)
            .spacing([22.0, 8.0])
            .show(ui, |ui| {
                ui.strong("Additional exposures");
                for label in [
                    "Active reversal",
                    "Active sham",
                    "Replay reversal",
                    "Replay sham",
                ] {
                    ui.strong(label);
                }
                ui.end_row();
                for (i, time) in probing::reversal::CHECKPOINTS.into_iter().enumerate() {
                    ui.label(time.to_string());
                    for (condition, arm) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        ui.monospace(number(self.rates[condition][arm][i]));
                    }
                    ui.end_row();
                }
            });
        ui.small("The old marker remains the physical marker that had control during acquisition.");
        ui.small(
            "See the Stage 9 report for paired contrasts, intervals, and decision-rule checks.",
        );
    }
}

struct DiscoveryStudy {
    choices: [[[u64; 3]; 8]; 2],
    blocks: u64,
}

impl DiscoveryStudy {
    fn run(blocks: impl IntoIterator<Item = probing::discovery::Block>) -> Self {
        use probing::discovery::{self, CHECKPOINTS, Phase};
        let mut choices = [[[0; 3]; 8]; 2];
        let mut count = 0;
        for block in blocks {
            count += 1;
            discovery::run_block(
                block,
                |row| {
                    let checkpoint = CHECKPOINTS.iter().position(|&t| t == row.bout).unwrap();
                    let scores = row.assays.map(|(_, assay)| u64::from(assay.new_choices));
                    for (i, branch) in choices.iter_mut().enumerate() {
                        if row.phase == Phase::Acquisition
                            || i == usize::from(row.phase == Phase::Sham)
                        {
                            for (total, score) in branch[checkpoint].iter_mut().zip(scores) {
                                *total += score;
                            }
                        }
                    }
                },
                |_, _, _| {},
            );
        }
        Self {
            choices,
            blocks: count,
        }
    }

    fn rate(&self, branch: usize, checkpoint: usize, arm: usize) -> f64 {
        100.0 * self.choices[branch][checkpoint][arm] as f64
            / (self.blocks * probing::discovery::SCENES as u64) as f64
    }

    fn show(&self, ui: &mut egui::Ui) {
        ui.heading(RichText::new("Stage 10 · Self-directed reversal").color(TEAL));
        ui.label("32,768 seed blocks · true reversal and sham from one history per block");
        ui.label("First probes at the new marker (%) in frozen assays.");
        ui.add_space(10.0);
        egui::ScrollArea::horizontal().show(ui, |ui| {
            egui::Grid::new("self_directed_reversal")
                .striped(true)
                .spacing([16.0, 8.0])
                .show(ui, |ui| {
                    for label in [
                        "Bouts",
                        "Active reversal",
                        "Active sham",
                        "Replay reversal",
                        "Replay sham",
                        "Blind reversal",
                        "Blind sham",
                    ] {
                        ui.strong(label);
                    }
                    ui.end_row();
                    for (i, bout) in probing::discovery::CHECKPOINTS.into_iter().enumerate() {
                        ui.label(bout.to_string());
                        for arm in 0..3 {
                            for branch in 0..2 {
                                ui.monospace(number(self.rate(branch, i, arm)));
                            }
                        }
                        ui.end_row();
                    }
                });
        });
        ui.small(
            "See the Stage 10 report for within-learner switches, intervals, and control checks.",
        );
    }
}

#[derive(Default)]
struct RevisitStudy {
    // Per policy and branch: retained switches, alarms, deadlines, random redirects.
    totals: [[[usize; 4]; 2]; 3],
}

impl RevisitStudy {
    fn run() -> Self {
        use probing::discovery::{
            Phase,
            revisit::{self, Trigger},
        };
        let mut study = Self::default();
        for block in revisit::blocks() {
            revisit::run(
                block,
                |row| {
                    let branch = usize::from(row.phase == Phase::Sham);
                    let counts = &mut study.totals[row.policy as usize][branch];
                    counts[0] += usize::from(row.switched(0));
                    for event in row.redirects {
                        let column = match event.reason {
                            Trigger::Alarm => 1,
                            Trigger::Deadline => 2,
                            Trigger::Random => 3,
                            Trigger::Ordinary => unreachable!(),
                        };
                        counts[column] += 1;
                    }
                },
                |_, _, _, _| {},
            );
        }
        study
    }

    fn show(&self, ui: &mut egui::Ui) {
        ui.heading(RichText::new("Stage 11 · Revisiting alternatives").color(TEAL));
        ui.label("32,768 roots · 4,096 bouts per continuation · 64 redirects per intervention");
        ui.label("Switches require old preference before, a new-site visit and new preference with exploration off.");
        ui.add_space(10.0);
        egui::Grid::new("revisits")
            .striped(true)
            .spacing([16.0, 8.0])
            .show(ui, |ui| {
                for label in [
                    "Policy", "Branch", "Switch %", "Alarm", "Deadline", "Random",
                ] {
                    ui.strong(label);
                }
                ui.end_row();
                for (policy, branches) in ["Baseline", "Surprise", "Random"]
                    .into_iter()
                    .zip(self.totals)
                {
                    for (branch, counts) in ["Reversal", "Sham"].into_iter().zip(branches) {
                        ui.label(policy);
                        ui.label(branch);
                        ui.monospace(number(
                            100.0 * counts[0] as f64 / probing::discovery::BLOCKS as f64,
                        ));
                        for value in &counts[1..] {
                            ui.monospace(value.to_string());
                        }
                        ui.end_row();
                    }
                }
            });
        ui.small("Trigger columns count redirected probes across all roots. Paired intervals and passive checks are in the Stage 11 report.");
    }
}

#[derive(Default)]
struct PulseStudy {
    target: usize,
    correct: [u64; 9],
    free_new: [u64; 5],
}

impl probing::discovery::revisit::pulse::Recorder for PulseStudy {
    fn snapshot(&mut self, row: probing::discovery::revisit::pulse::Snapshot) {
        // Each reversal snapshot includes both markers. Filter by the root's
        // physical new marker in the per-block receiver.
        if row.phase == probing::discovery::Phase::Reversal
            && row.time == 4096
            && row.marker == self.target
        {
            for (total, score) in self.correct.iter_mut().zip(row.scores) {
                *total += u64::from(score.correct());
            }
            for (total, score) in self.free_new.iter_mut().zip(row.free) {
                *total += u64::from(score.new_choices);
            }
        }
    }
}

impl PulseStudy {
    fn run() -> Self {
        use probing::discovery::revisit::pulse;
        let mut study = Self::default();
        for block in pulse::blocks() {
            study.target = block.new_marker();
            pulse::run(block, &mut study);
        }
        study
    }
    fn accuracy(&self, index: usize) -> f64 {
        100.0 * self.correct[index] as f64 / (64 * probing::discovery::BLOCKS) as f64
    }
    fn show(&self, ui: &mut egui::Ui) {
        ui.heading(RichText::new("Stage 12 · Command and pulse").color(TEAL));
        ui.label("32,768 roots · true reversal · final new-marker assay");
        ui.label("Free choice measures site preference. Matched accuracy gives each command equal weight.");
        egui::Grid::new("pulse")
            .striped(true)
            .spacing([16.0, 8.0])
            .show(ui, |ui| {
                for label in ["History", "Free choice new %", "Aligned %", "Inverted %"] {
                    ui.strong(label);
                }
                ui.end_row();
                for (i, (arm, read)) in [
                    ("Active", 0),
                    ("Shuffled", 2),
                    ("Replay", 4),
                    ("Action-blind", 6),
                    ("Labelled copy", 7),
                ]
                .into_iter()
                .enumerate()
                {
                    ui.label(arm);
                    ui.monospace(number(
                        100.0 * self.free_new[i] as f64 / (32 * probing::discovery::BLOCKS) as f64,
                    ));
                    ui.monospace(number(self.accuracy(read)));
                    ui.monospace(if read == 6 {
                        "—".into()
                    } else {
                        number(self.accuracy(read + 1))
                    });
                    ui.end_row();
                }
            });
        ui.label(format!(
            "Active minus shuffled · {} percentage points",
            signed(self.accuracy(0) - self.accuracy(2))
        ));
        ui.small("Counts and decisions verified against the labelled copy. See the report for paired intervals.");
    }
}

#[derive(Default)]
struct CoverageRoot {
    old: usize,
    controlled: [Option<probing::discovery::revisit::pulse::Snapshot>; 2],
    changes: [[usize; 4]; 2],
}
impl probing::discovery::revisit::pulse::Recorder for CoverageRoot {
    fn snapshot(&mut self, row: probing::discovery::revisit::pulse::Snapshot) {
        let sham = usize::from(row.phase == probing::discovery::Phase::Sham);
        if row.time == 4096 && row.marker == self.old ^ (1 - sham) {
            self.controlled[sham] = Some(row);
        }
    }
    fn online(
        &mut self,
        phase: probing::discovery::Phase,
        _: usize,
        e: &probing::discovery::revisit::Event,
    ) {
        if e.trigger != probing::discovery::revisit::Trigger::Ordinary {
            let change = (e.probe.marker() ^ e.proposal.0) + 2 * (e.probe.command ^ e.proposal.1);
            self.changes[usize::from(phase == probing::discovery::Phase::Sham)][change] += 1;
        }
    }
}

#[derive(Default)]
struct CoverageStudy {
    roots: usize,
    totals: [[[usize; 4]; 3]; 2],
    changes: [[[usize; 4]; 3]; 2],
}
impl CoverageStudy {
    fn run(blocks: impl Iterator<Item = probing::discovery::Block>) -> Self {
        let mut study = Self::default();
        for block in blocks {
            let mut outputs = std::array::from_fn(|_| CoverageRoot {
                old: block.old_marker,
                ..Default::default()
            });
            probing::discovery::revisit::pulse::coverage::run(block, &mut outputs);
            study.roots += 1;
            for b in 0..2 {
                let reference = outputs[0].controlled[b].as_ref().unwrap();
                let [a, z] = reference.counts[0].map(|x| x.iter().flatten().sum::<u32>());
                let minority = usize::from(a >= z);
                for (i, output) in outputs.iter().enumerate() {
                    let scores = output.controlled[b].as_ref().unwrap().scores;
                    let correct = |c: usize| usize::from(scores[0].stay[c] + scores[0].leave[c]);
                    let row = [
                        2 * correct(minority),
                        2 * correct(1 - minority),
                        usize::from(scores[0].correct()),
                        usize::from(scores[2].correct()),
                    ];
                    for (j, value) in row.into_iter().enumerate() {
                        study.totals[b][i][j] += value;
                        study.changes[b][i][j] += output.changes[b][j];
                    }
                }
            }
        }
        study
    }
    fn rates(&self, b: usize, i: usize) -> [f64; 4] {
        self.totals[b][i].map(|v| 100. * v as f64 / (64 * self.roots) as f64)
    }
    fn show(&self, ui: &mut egui::Ui) {
        ui.heading(RichText::new("Stage 13 · Command coverage").color(TEAL));
        ui.label("32,768 roots · 64 scheduled probes per continuation · command ranks fixed by R");
        ui.label("R redirects to the opposite marker. S and C schedule 32 probes per marker. C targets the less used command.");
        for (b, title) in ["True reversal · new marker", "Sham · old marker"]
            .iter()
            .enumerate()
        {
            ui.add_space(8.);
            ui.strong(*title);
            egui::Grid::new(("coverage", b))
                .striped(true)
                .spacing([14., 6.])
                .show(ui, |ui| {
                    for h in [
                        "Policy",
                        "Minority %",
                        "Majority %",
                        "Active %",
                        "Shuffled %",
                        "Gap (pp)",
                    ] {
                        ui.strong(h);
                    }
                    ui.end_row();
                    for (i, p) in ["R · Reference", "S · Sites", "C · Commands"]
                        .iter()
                        .enumerate()
                    {
                        ui.label(*p);
                        let row = self.rates(b, i);
                        for x in row {
                            ui.monospace(number(x));
                        }
                        ui.monospace(signed(row[2] - row[3]));
                        ui.end_row();
                    }
                });
            ui.label(format!(
                "Minority accuracy · C minus S   {} pp",
                signed(self.rates(b, 2)[0] - self.rates(b, 1)[0])
            ));
            ui.collapsing(format!("Scheduled changes · {title}"), |ui| {
                for (p, [none, m, c, both]) in ["R", "S", "C"].into_iter().zip(self.changes[b]) {
                    ui.monospace(format!(
                        "{p}   Marker only {m}   Command only {c}   Both {both}   Neither {none}"
                    ));
                }
            });
        }
        ui.small("Gap is active minus shuffled. See the archived paired intervals for the +5 pp decision rule.");
    }
}

// Read the verified archive without silently launching a new training cohort.
struct ViabilityView {
    stage: Stage,
    rows: Vec<Vec<f64>>,
    context: usize,
    compare: usize,
}

impl ViabilityView {
    fn interval(stage: Stage, name: &str) -> [f64; 3] {
        let intervals = if stage == Stage::Maintenance {
            include_str!("../../experiments/17-preserving-alternative-experience/intervals.csv")
        } else if stage == Stage::Attribution {
            include_str!("../../experiments/16-exploration-and-environment/intervals.csv")
        } else {
            include_str!("../../experiments/15-reserve-trajectory/intervals.csv")
        };
        let mut row = intervals
            .lines()
            .filter_map(|line| line.split_once(','))
            .find(|(key, _)| *key == name)
            .expect("archived estimate")
            .1
            .split(',');
        std::array::from_fn(|_| row.next().unwrap().parse().unwrap())
    }

    fn load(stage: Stage) -> Self {
        let data = if stage == Stage::Maintenance {
            include_str!("../../experiments/17-preserving-alternative-experience/dashboard.csv")
        } else if stage == Stage::Attribution {
            include_str!("../../experiments/16-exploration-and-environment/dashboard.csv")
        } else if stage == Stage::Trajectory {
            include_str!("../../experiments/15-reserve-trajectory/dashboard.csv")
        } else {
            include_str!("../../experiments/14-exploration-and-viability/dashboard.csv")
        };
        let rows = data
            .lines()
            .map(|line| line.split(',').map(|x| x.parse().unwrap()).collect())
            .collect();
        Self {
            rows,
            stage,
            context: 8,
            compare: if stage == Stage::Trajectory { 4 } else { 1 },
        }
    }
    fn show(&mut self, ui: &mut egui::Ui) {
        let labels: &[&str] = if self.stage == Stage::Maintenance {
            &[
                "H · Recent alternative",
                "A · Lifetime exposure",
                "D · Recent redirect",
                "H1 · Always present",
                "K · Rigid refresh",
                "Y · Exchanged schedule",
                "G · Greedy",
                "R · Random slots",
            ]
        } else if self.stage == Stage::Attribution {
            &[
                "A · Correct pairing",
                "P · Shuffled pairing",
                "C · Fees only",
                "T · Reserve history",
                "N · Adjusted history",
                "Aπ · Shuffled at test",
                "AØ · Neutral at test",
                "G · Greedy",
                "R · Random slots",
                "S · Balanced sites",
                "A · 64 episodes",
                "P · 64 episodes",
                "C · 64 episodes",
                "T · 64 episodes",
                "N · 64 episodes",
            ]
        } else if self.stage == Stage::Trajectory {
            &[
                "T · Reserve history",
                "Y · Yoked",
                "G · Greedy",
                "B · Matched error",
                "L · Stage 14 rule",
                "R · Random slots",
                "S · Balanced sites",
                "N · Adjusted history",
                "T · 64 episodes",
                "B · 64 episodes",
                "L · 64 episodes",
                "N · 64 episodes",
            ]
        } else {
            &[
                "L · Learned",
                "Y · Yoked",
                "G · Greedy",
                "E · Reserve blind",
                "P · Price blind",
                "R · Random slots",
                "S · Balanced sites",
                "L · 64 episodes",
                "E · 64 episodes",
                "P · 64 episodes",
            ]
        };
        ui.heading(
            RichText::new(if self.stage == Stage::Maintenance {
                "Stage 17 · Preserving alternative experience"
            } else if self.stage == Stage::Attribution {
                "Stage 16 · Exploration, environment and viability"
            } else if self.stage == Stage::Trajectory {
                "Stage 15 · Reserve history and exploration"
            } else {
                "Stage 14 · Exploration and survival"
            })
            .color(TEAL),
        );
        if self.stage == Stage::Maintenance {
            let [gain, lo, hi] = Self::interval(self.stage, "recognition48 H-A");
            let verdict = if lo > 1. {
                "Pass"
            } else if hi <= 1. {
                "Miss"
            } else {
                "Inconclusive"
            };
            ui.label(format!("All contexts   /   Recognition H − A at +48   {gain:+.3} pp   /   95% interval [{lo:+.3}, {hi:+.3}]   /   +1 pp target · {verdict}"));
            ui.small("A switch counts only with a visit and a change of ordinary preference. Reversal and sham share the same starting history.");
            ui.collapsing(
                "Preparation and viability · exploratory after a primary miss",
                |ui| {
                    for (label, key) in [
                        ("Readiness before change", "readiness H-A"),
                        ("Lifetime overall", "v H-A"),
                        ("Lifetime in reversal", "v0 H-A"),
                        ("Lifetime in sham", "v1 H-A"),
                        ("Earlier behavior with a common continuation", "HA-AA"),
                        ("Contribution of one recent observation", "intact-minus"),
                    ] {
                        let [v, lo, hi] = Self::interval(self.stage, key);
                        ui.label(format!("{label}   {v:+.3} pp   [{lo:+.3}, {hi:+.3}]"));
                    }
                },
            );
        } else if self.stage == Stage::Attribution {
            let [gain, lo, hi] = Self::interval(self.stage, "A minus P");
            let verdict = if lo > 2. {
                "Pass"
            } else if hi <= 2. {
                "Miss"
            } else {
                "Inconclusive"
            };
            ui.label(format!("All contexts   /   Lifetime A − P {gain:+.3} pp   /   95% interval [{lo:+.3}, {hi:+.3}]   /   +2 pp target · {verdict}"));
            ui.collapsing("Which difference does each comparison measure?", |ui|{
                ui.label("Environment · Compare reversal and sham while holding the schedule fixed.");
                ui.label("Fee · Waive only the surcharge on the same exploratory probes.");
                ui.label("Action · Compare waived exploration with ordinary probes in the same environment.");
                ui.small("These are evaluator interventions. The agent sees only its history of actions and returns.");
            });
        } else if self.stage == Stage::Trajectory {
            let [gain, lo, hi] = Self::interval(self.stage, "Primary");
            let verdict = if lo > 0. {
                "Positive"
            } else if hi <= 0. {
                "Miss"
            } else {
                "Inconclusive"
            };
            ui.label(format!("All contexts   /   Timing gain {gain:+.4} pp   /   95% interval [{lo:+.4}, {hi:+.4}]   /   {verdict}"));
            ui.collapsing("How often did the action change at the same reserve?", |ui|{
                ui.small("Exploratory comparisons on supported histories. Each row changes only the history code. Intervals use whole panels.");
                for name in ["Decline→Stable","Decline→Recovery","Stable→Recovery"] {
                    let [rate,lo,hi]=Self::interval(self.stage,name);
                    ui.label(format!("{name}    {rate:.2}%    [ {lo:.2}%, {hi:.2}% ]"));
                }
            });
        }
        ui.label("Archived study   /   128 controllers   /   32,768 held-out roots   /   All deaths included");
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.context, 8, "All contexts");
            for (i, name) in ["Reversal", "Sham"].iter().enumerate() {
                ui.strong(*name);
                for (j, setting) in ["64 +0", "64 +4", "192 +0", "192 +4"].iter().enumerate() {
                    ui.selectable_value(&mut self.context, i * 4 + j, *setting);
                }
            }
        });
        ui.small(format!("Settings show starting reserve and surcharge. Select a policy below to compare it with {}.",labels[0]));
        let other = Color32::from_rgb(167, 85, 25);
        ui.horizontal(|ui| {
            ui.strong("Survival");
            ui.colored_label(TEAL, labels[0]);
            ui.colored_label(other, labels[self.compare]);
        });
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 156.), egui::Sense::hover());
        let graph = rect.shrink2(egui::vec2(40., 16.));
        let painter = ui.painter();
        for level in [0, 50, 100] {
            let y = graph.bottom() - graph.height() * level as f32 / 100.;
            painter.hline(
                graph.x_range(),
                y,
                egui::Stroke::new(1., Color32::LIGHT_GRAY),
            );
            painter.text(
                egui::pos2(graph.left() - 5., y),
                egui::Align2::RIGHT_CENTER,
                format!("{level}%"),
                egui::FontId::monospace(11.),
                INK,
            );
        }
        for t in [0, 1024, 2048, 3072, 4096] {
            painter.text(
                egui::pos2(
                    graph.left() + graph.width() * t as f32 / 4096.,
                    graph.bottom() + 3.,
                ),
                egui::Align2::CENTER_TOP,
                t.to_string(),
                egui::FontId::monospace(11.),
                INK,
            );
        }
        for (arm, color) in [(self.compare, other), (0, TEAL)] {
            let curve = &self.rows[arm * 9 + self.context][5..];
            let points = curve
                .iter()
                .enumerate()
                .map(|(i, &v)| {
                    egui::pos2(
                        graph.left() + graph.width() * i as f32 / 64.,
                        graph.bottom() - graph.height() * v as f32 / 100.,
                    )
                })
                .collect();
            painter.add(egui::Shape::line(points, egui::Stroke::new(2.5, color)));
        }
        egui::Grid::new("viability")
            .striped(true)
            .spacing([16., 4.])
            .show(ui, |ui| {
                for title in [
                    "Policy",
                    "Bouts alive",
                    "Lifetime %",
                    "End alive %",
                    "Redirects",
                ] {
                    ui.strong(title);
                }
                ui.end_row();
                for (i, &label) in labels.iter().enumerate() {
                    let row = &self.rows[i * 9 + self.context];
                    if i == 0 {
                        ui.colored_label(TEAL, label);
                    } else {
                        ui.selectable_value(&mut self.compare, i, label);
                    }
                    for v in [row[2] * 40.96, row[2], row[69], row[3]] {
                        ui.monospace(number(v));
                    }
                    ui.end_row();
                }
            });
        ui.small("Curves sample end-of-bout survival every 64 bouts. Lifetime counts the fatal bout. See the report for paired intervals.");
    }
}

enum Results {
    Viability(ViabilityView),
    Coverage(Box<CoverageStudy>),
    Pulse(PulseStudy),
    Revisit(Box<RevisitStudy>),
    Pairwise(Study),
    Sweep(Box<Sweep>),
    Validation(Vec<Sweep>),
    Probing(ProbeStudy),
    ProbeHistory(HistoryStudy),
    ContingencyReversal(Box<ReversalStudy>),
    SelfDirectedReversal(Box<DiscoveryStudy>),
}

impl Results {
    fn run(config: Config) -> Result<Self, &'static str> {
        match config.stage {
            Stage::Maintenance | Stage::Attribution | Stage::Trajectory | Stage::Viability => {
                Ok(Self::Viability(ViabilityView::load(config.stage)))
            }
            Stage::Coverage => Ok(Self::Coverage(Box::new(CoverageStudy::run(
                probing::discovery::revisit::pulse::coverage::blocks(),
            )))),
            Stage::Pulse => Ok(Self::Pulse(PulseStudy::run())),
            Stage::Revisit => Ok(Self::Revisit(Box::new(RevisitStudy::run()))),
            Stage::SelfDirectedReversal => Ok(Self::SelfDirectedReversal(Box::new(
                DiscoveryStudy::run(probing::discovery::blocks()),
            ))),
            Stage::ContingencyReversal => {
                Ok(Self::ContingencyReversal(Box::new(ReversalStudy::run())))
            }
            Stage::ProbeHistory => Ok(Self::ProbeHistory(HistoryStudy::run())),
            Stage::ActiveProbing => ProbeStudy::run(probing::Config {
                first_transfer_seed: config.seed,
                seed_pairs: config.seeds,
            })
            .map(Self::Probing),
            Stage::Validation => BaitTiming::ALL
                .into_iter()
                .map(|timing| Sweep::run_at(config, timing))
                .collect::<Result<Vec<_>, _>>()
                .map(Self::Validation),
            Stage::Sweep | Stage::ShiftedSweep | Stage::IsolatedTiming => {
                Sweep::run(config).map(Box::new).map(Self::Sweep)
            }
            _ => Study::run(config).map(Self::Pairwise),
        }
    }
}

#[derive(Default)]
struct App {
    config: Config,
    validation_timing: BaitTiming,
    seed_input: String,
    results: Option<Results>,
    pending: Option<Receiver<Result<Results, &'static str>>>,
    error: Option<&'static str>,
    pair_index: usize,
}

impl App {
    fn start(&mut self, ctx: &egui::Context) {
        let seed = if self.config.stage == Stage::Maintenance {
            540000
        } else if self.config.stage == Stage::Attribution {
            440000
        } else if self.config.stage == Stage::Trajectory {
            340000
        } else if self.config.stage == Stage::Viability {
            240000
        } else if self.config.stage == Stage::Coverage {
            probing::discovery::revisit::pulse::coverage::FIRST
        } else if self.config.stage == Stage::Pulse {
            probing::discovery::revisit::pulse::FIRST
        } else if self.config.stage == Stage::Revisit {
            probing::discovery::revisit::FIRST
        } else if self.config.stage == Stage::SelfDirectedReversal {
            probing::discovery::FIRST_ROOT
        } else if self.config.stage == Stage::ContingencyReversal {
            probing::reversal::FIRST_ASSAY_SEED
        } else if self.config.stage == Stage::ProbeHistory {
            probing::history::FIRST_TRANSFER_SEED
        } else if let Ok(seed) = self.seed_input.trim().parse::<u64>() {
            seed
        } else {
            self.error = Some("The first seed must be a non-negative 64-bit integer.");
            return;
        };
        let (tx, rx) = mpsc::channel();
        let config = Config {
            seed,
            ..self.config
        };
        let ctx = ctx.clone();
        self.pending = Some(rx);
        self.error = None;
        std::thread::spawn(move || {
            let _ = tx.send(Results::run(config));
            ctx.request_repaint();
        });
    }

    fn poll(&mut self) {
        let Some(pending) = &self.pending else { return };
        match pending.try_recv() {
            Ok(Ok(results)) => {
                self.results = Some(results);
                self.pair_index = 0;
            }
            Ok(Err(error)) => self.error = Some(error),
            Err(TryRecvError::Disconnected) => self.error = Some("The run was interrupted."),
            Err(TryRecvError::Empty) => return,
        }
        self.pending = None;
    }
}

fn trap_share(episode: &Episode) -> f64 {
    100.0 * episode.trap_ticks as f64 / episode.ticks_alive as f64
}

fn early_rate(episode: &Episode) -> f64 {
    100.0 * episode.early_departures as f64 / episode.ticks_alive as f64
}

fn number(value: f64) -> String {
    format!("{value:.2}")
}

fn signed(value: f64) -> String {
    format!("{value:+.2}")
}

fn table_header(ui: &mut egui::Ui, first: &str, control: &str) {
    for label in [first, control, "Reactive + M4", "Δ M4 − Control"] {
        ui.strong(label);
    }
    ui.end_row();
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.poll();
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading(RichText::new("Delayed bait").size(32.0).color(INK));
                ui.label("Paired experiments  ·  Embodied Mind");

                ui.add_space(14.0);
                ui.add_enabled_ui(self.pending.is_none(), |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.selectable_value(
                            &mut self.config.stage,
                            Stage::Reactive,
                            "Stage 1 · Reactive",
                        );
                        ui.selectable_value(
                            &mut self.config.stage,
                            Stage::FixedDwell,
                            "Stage 2 · Fixed dwell",
                        );
                        ui.selectable_value(
                            &mut self.config.stage,
                            Stage::Sweep,
                            "Stage 3 · Dwell sweep",
                        );
                        ui.selectable_value(
                            &mut self.config.stage,
                            Stage::ShiftedSweep,
                            "Stage 4 · Shifted timing",
                        );
                        ui.selectable_value(
                            &mut self.config.stage,
                            Stage::IsolatedTiming,
                            "Stage 5 · Isolated timing",
                        );
                        ui.selectable_value(
                            &mut self.config.stage,
                            Stage::Validation,
                            "Stage 6 · New seeds",
                        );
                        ui.selectable_value(
                            &mut self.config.stage,
                            Stage::ActiveProbing,
                            "Stage 7 · Active probing",
                        );
                        ui.selectable_value(
                            &mut self.config.stage,
                            Stage::ProbeHistory,
                            "Stage 8 · History of control",
                        );
                        ui.selectable_value(
                            &mut self.config.stage,
                            Stage::ContingencyReversal,
                            "Stage 9 · Contingency reversal",
                        );
                        ui.selectable_value(
                            &mut self.config.stage,
                            Stage::SelfDirectedReversal,
                            "Stage 10 · Self-directed reversal",
                        );
                        ui.selectable_value(
                            &mut self.config.stage,
                            Stage::Revisit,
                            "Stage 11 · Revisiting alternatives",
                        );
                        ui.selectable_value(
                            &mut self.config.stage,
                            Stage::Pulse,
                            "Stage 12 · Command and pulse",
                        );
                        ui.selectable_value(
                            &mut self.config.stage,
                            Stage::Coverage,
                            "Stage 13 · Command coverage",
                        );
                        ui.selectable_value(
                            &mut self.config.stage,
                            Stage::Viability,
                            "Stage 14 · Exploration and survival",
                        );
                        ui.selectable_value(
                            &mut self.config.stage,
                            Stage::Trajectory,
                            "Stage 15 · Reserve history",
                        );
                        ui.selectable_value(
                            &mut self.config.stage,
                            Stage::Attribution,
                            "Stage 16 · Exploration and environment",
                        );
                        ui.selectable_value(
                            &mut self.config.stage,
                            Stage::Maintenance,
                            "Stage 17 · Preserving alternatives",
                        );
                    });
                    if self.config.stage == Stage::IsolatedTiming {
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Timing condition");
                            ui.selectable_value(
                                &mut self.config.isolated_timing,
                                BaitTiming::NutrientDelay,
                                "Nutrient delay only",
                            );
                            ui.selectable_value(
                                &mut self.config.isolated_timing,
                                BaitTiming::EarlierTrapDamage,
                                "Earlier trap damage only",
                            );
                        });
                    }
                });

                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    if matches!(
                        self.config.stage,
                        Stage::ProbeHistory
                            | Stage::ContingencyReversal
                            | Stage::SelfDirectedReversal
                            | Stage::Revisit
                            | Stage::Pulse
                            | Stage::Coverage
                            | Stage::Viability
                            | Stage::Trajectory
                            | Stage::Attribution
                            | Stage::Maintenance
                    ) {
                        ui.label("Approved seed ranges and timing");
                    } else {
                        let probing_stage = self.config.stage == Stage::ActiveProbing;
                        ui.label(if probing_stage {
                            "First transfer seed"
                        } else {
                            "First seed"
                        });
                        ui.add(
                            egui::TextEdit::singleline(&mut self.seed_input).desired_width(145.0),
                        );
                        ui.label("Pairs");
                        ui.add(DragValue::new(&mut self.config.seeds).range(1..=1000));
                        if !probing_stage {
                            ui.label("Ticks");
                            ui.add(DragValue::new(&mut self.config.ticks).range(1..=MAX_TICKS));
                        }
                    }
                    if ui
                        .add_enabled(
                            self.pending.is_none(),
                            egui::Button::new(
                                if matches!(
                                    self.config.stage,
                                    Stage::Viability
                                        | Stage::Trajectory
                                        | Stage::Attribution
                                        | Stage::Maintenance
                                ) {
                                    "View archived study"
                                } else {
                                    "Run experiment"
                                },
                            ),
                        )
                        .clicked()
                    {
                        self.start(ctx);
                    }
                    if self.pending.is_some() {
                        ui.spinner();
                        ui.label("Running experiment…");
                    }
                });
                if let Some(error) = self.error {
                    ui.colored_label(Color32::DARK_RED, error);
                }

                let Some(results) = &mut self.results else {
                    return;
                };
                ui.add_space(14.0);
                ui.separator();
                let study = match results {
                    Results::Pairwise(study) => study,
                    Results::Viability(study) => {
                        study.show(ui);
                        return;
                    }
                    Results::Coverage(study) => {
                        study.show(ui);
                        return;
                    }
                    Results::Pulse(study) => {
                        study.show(ui);
                        return;
                    }
                    Results::Revisit(study) => {
                        study.show(ui);
                        return;
                    }
                    Results::SelfDirectedReversal(study) => {
                        study.show(ui);
                        return;
                    }
                    Results::ContingencyReversal(study) => {
                        study.show(ui);
                        return;
                    }
                    Results::ProbeHistory(study) => {
                        study.show(ui);
                        return;
                    }
                    Results::Probing(study) => {
                        study.show(ui);
                        return;
                    }
                    Results::Validation(sweeps) => {
                        ui.horizontal_wrapped(|ui| {
                            for (timing, name) in [
                                (BaitTiming::Original, "Original timing"),
                                (BaitTiming::NutrientDelay, "Nutrient delay only"),
                                (BaitTiming::EarlierTrapDamage, "Earlier trap damage only"),
                                (BaitTiming::Shifted, "Both shifts"),
                            ] {
                                ui.selectable_value(&mut self.validation_timing, timing, name);
                            }
                        });
                        if let Some(sweep) = sweeps
                            .iter()
                            .find(|sweep| sweep.timing == self.validation_timing)
                        {
                            sweep.show(ui);
                        }
                        return;
                    }
                    Results::Sweep(sweep) => {
                        sweep.show(ui);
                        return;
                    }
                };
                let (title, control) = if study.config.stage == Stage::FixedDwell {
                    ("Stage 2 results", "Fixed dwell")
                } else {
                    ("Stage 1 results", "Reactive")
                };
                ui.heading(RichText::new(title).color(TEAL));
                if study.config.stage == Stage::FixedDwell {
                    ui.label(format!(
                        "The fixed-dwell control leaves after {FIXED_DWELL_TICKS} contact ticks."
                    ));
                }
                ui.label(format!(
                    "{} pairs  ·  Seeds {}–{}  ·  {} ticks per episode",
                    study.rows.len(),
                    study.config.seed,
                    study.rows.last().unwrap().seed,
                    study.config.ticks
                ));
                ui.add_space(6.0);
                egui::Grid::new("study")
                    .striped(true)
                    .spacing([22.0, 8.0])
                    .show(ui, |ui| {
                        table_header(ui, "Mean per seed", control);
                        let metrics = [
                            (
                                "Trap ticks per 100 ticks alive",
                                study.means(|r| &r.pair, trap_share),
                            ),
                            (
                                "Early nutrient departures per 100 ticks alive",
                                study.means(|r| &r.pair, early_rate),
                            ),
                            (
                                "Ticks alive",
                                study.means(|r| &r.pair, |e| e.ticks_alive as f64),
                            ),
                            (
                                "Total trap ticks",
                                study.means(|r| &r.pair, |e| e.trap_ticks as f64),
                            ),
                            (
                                "Trap ticks per 100 matched-window ticks",
                                study.means(|r| &r.common, trap_share),
                            ),
                        ];
                        for (label, (a, b)) in metrics {
                            ui.label(label);
                            ui.monospace(number(a));
                            ui.monospace(number(b));
                            ui.monospace(signed(b - a));
                            ui.end_row();
                        }
                    });
                ui.small("The matched window ends at the shorter time alive in each pair.");

                ui.add_space(18.0);
                ui.separator();
                ui.horizontal(|ui| {
                    ui.heading(RichText::new("Inspect pair").color(TEAL));
                    ui.label("Pair");
                    let mut pair_number = self.pair_index + 1;
                    if ui
                        .add(DragValue::new(&mut pair_number).range(1..=study.rows.len()))
                        .changed()
                    {
                        self.pair_index = pair_number - 1;
                    }
                    ui.label(format!("Seed {}", study.rows[self.pair_index].seed));
                });
                let row = &study.rows[self.pair_index];
                egui::Grid::new("pair")
                    .striped(true)
                    .spacing([22.0, 8.0])
                    .show(ui, |ui| {
                        table_header(ui, "Counts per episode", control);
                        let a = &row.pair.reactive;
                        let b = &row.pair.reactive_m4;
                        for (label, a, b) in [
                            ("Ticks alive", a.ticks_alive, b.ticks_alive),
                            ("Trap ticks", a.trap_ticks, b.trap_ticks),
                            (
                                "Nutrient encounters",
                                a.nutrient_encounters,
                                b.nutrient_encounters,
                            ),
                            (
                                "Departures before the first nutrient payout",
                                a.early_departures,
                                b.early_departures,
                            ),
                            (
                                "Censored nutrient encounters",
                                a.censored_nutrient_encounters,
                                b.censored_nutrient_encounters,
                            ),
                        ] {
                            ui.label(label);
                            ui.monospace(a.to_string());
                            ui.monospace(b.to_string());
                            ui.monospace(format!("{:+}", b as i64 - a as i64));
                            ui.end_row();
                        }
                    });
            });
        });
    }
}

fn main() -> eframe::Result {
    eframe::run_native(
        "Embodied Mind · Delayed bait",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([840.0, 700.0])
                .with_min_inner_size([640.0, 440.0]),
            ..Default::default()
        },
        Box::new(|context| {
            context.egui_ctx.set_visuals(egui::Visuals::light());
            let mut app = App {
                seed_input: Config::default().seed.to_string(),
                ..App::default()
            };
            app.start(&context.egui_ctx);
            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use embodied_mind_rust::{VALIDATION_FIRST_SEED, VALIDATION_SEEDS};

    fn original_config(stage: Stage) -> Config {
        Config {
            stage,
            seed: 2000,
            ..Config::default()
        }
    }

    #[test]
    fn desktop_reversal_summary_matches_the_approved_run() {
        let Results::ContingencyReversal(study) = Results::run(Config::default()).unwrap() else {
            panic!("expected the contingency-reversal study");
        };
        assert_eq!(number(study.rates[0][0][0]), "0.00");
        assert_eq!(number(study.rates[0][0][3]), "46.78");
        assert_eq!(number(study.rates[0][0][4]), "100.00");
        assert_eq!(number(study.rates[1][0][4]), "0.00");
        assert_eq!(number(study.rates[0][1][4]), "47.25");
    }

    #[test]
    fn archived_trajectory_intervals() {
        for key in [
            "Primary",
            "Decline→Stable",
            "Decline→Recovery",
            "Stable→Recovery",
        ] {
            let [center, lo, hi] = ViabilityView::interval(Stage::Trajectory, key);
            assert!(lo <= center && center <= hi);
            if key == "Primary" {
                assert!(lo < 0. && hi > 0.);
            } else {
                assert!(lo > 5.);
            }
        }
    }
    #[test]
    fn archived_maintenance_uses_all_lives() {
        let v = ViabilityView::load(Stage::Maintenance);
        assert_eq!(v.rows.len(), 72);
        for (i, row) in v.rows.iter().enumerate() {
            assert_eq!(row.len(), 70);
            assert_eq!((row[0] as usize, row[1] as usize), (i / 9, i % 9));
            assert!(row[5..].windows(2).all(|w| w[0] >= w[1]));
        }
        let [primary, lo, hi] = ViabilityView::interval(Stage::Maintenance, "recognition48 H-A");
        assert!(0. < lo && lo < primary && primary < hi && hi < 1.);
        let [lifetime, _, _] = ViabilityView::interval(Stage::Maintenance, "v H-A");
        assert!((v.rows[8][2] - v.rows[17][2] - lifetime).abs() < 1e-7);
    }
    #[test]
    fn archived_pairing_uses_paired_whole_lives() {
        let v = ViabilityView::load(Stage::Attribution);
        assert_eq!(v.rows.len(), 135);
        let [center, lo, hi] = ViabilityView::interval(Stage::Attribution, "A minus P");
        assert!(lo <= center && center <= hi);
        assert!((v.rows[8][2] - v.rows[17][2] - center).abs() < 1e-7);
        for (i, row) in v.rows.iter().enumerate() {
            assert_eq!(row.len(), 70);
            assert_eq!((row[0] as usize, row[1] as usize), (i / 9, i % 9));
            assert!(row[5..].windows(2).all(|w| w[0] >= w[1]));
        }
    }
    #[test]
    fn archived_survival_is_monotonic() {
        for trajectory in [false, true] {
            let v = ViabilityView::load(if trajectory {
                Stage::Trajectory
            } else {
                Stage::Viability
            });
            assert_eq!(v.rows.len(), if trajectory { 108 } else { 90 });
            for (i, row) in v.rows.iter().enumerate() {
                assert_eq!(row.len(), 70);
                assert_eq!((row[0] as usize, row[1] as usize), (i / 9, i % 9));
                assert_eq!(row[5], 100.);
                assert!(row[5..].windows(2).all(|w| w[0] >= w[1]));
            }
            assert_eq!(
                number(v.rows[8][2]),
                if trajectory { "42.14" } else { "45.16" }
            );
        }
    }
    #[test]
    #[ignore = "recomputes the six Stage 13 continuations for every root"]
    fn desktop_coverage_totals() {
        let study = CoverageStudy::run(probing::discovery::revisit::pulse::coverage::blocks());
        assert_eq!(study.roots, 32768);
        for b in 0..2 {
            for i in 0..3 {
                assert_eq!(study.changes[b][i].iter().sum::<usize>(), 64 * study.roots);
                let [minority, majority, active, _] = study.totals[b][i];
                assert_eq!(minority + majority, 2 * active);
            }
        }
        assert_eq!(
            study.totals,
            [
                [
                    [1438180, 1835708, 1636944, 1217446],
                    [1779840, 1824548, 1802194, 1074878],
                    [1813368, 1829868, 1821618, 1062444]
                ],
                [
                    [1049884, 1834772, 1442328, 1351714],
                    [1821360, 1833900, 1827630, 1064250],
                    [1834384, 1834748, 1834566, 1070970]
                ]
            ]
        );
        assert_eq!(
            study.changes,
            [
                [
                    [0, 1050259, 0, 1046893],
                    [520039, 529507, 519378, 528228],
                    [24740, 528089, 1014783, 529540]
                ],
                [
                    [0, 1048029, 0, 1049123],
                    [522723, 524896, 524245, 525288],
                    [29607, 524211, 1017394, 525940]
                ]
            ]
        );
    }

    #[test]
    #[ignore = "recomputes all 32,768 Stage 12 blocks"]
    fn desktop_pulse_totals_match_archive() {
        let study = PulseStudy::run();
        assert_eq!(number(study.accuracy(0)), "77.98");
        assert_eq!(number(study.accuracy(1)), "22.02");
        assert_eq!(number(study.accuracy(2)), "58.09");
        assert_eq!(number(study.accuracy(6)), "50.00");
        assert_eq!(study.correct[0], study.correct[7]);
    }

    #[test]
    #[ignore = "recomputes all Stage 11 blocks"]
    fn desktop_revisit_totals_match_archive() {
        let study = RevisitStudy::run();
        assert_eq!(study.totals[0][0], [242, 0, 0, 0]);
        assert_eq!(study.totals[1][0], [29246, 1484465, 612687, 0]);
        assert_eq!(study.totals[1][1], [6, 1459357, 637795, 0]);
        assert_eq!(study.totals[2][0], [29248, 0, 0, 2097152]);
        assert_eq!(study.totals[2][1], [1, 0, 0, 2097152]);
    }

    #[test]
    fn desktop_discovery_summary_shares_baseline_and_preserves_branch_and_arm() {
        let block = probing::discovery::Block {
            root: 59101,
            old_marker: 0,
            polarity: 1,
        };
        let study = DiscoveryStudy::run([block]);
        assert_eq!(study.choices[0][0], study.choices[1][0]);
        probing::discovery::run_block(
            block,
            |row| {
                if row.bout == probing::discovery::FINAL_BOUT {
                    let branch = usize::from(row.phase == probing::discovery::Phase::Sham);
                    for (arm, (_, score)) in row.assays.iter().enumerate() {
                        assert_eq!(
                            study.rate(branch, 7, arm),
                            f64::from(score.new_choices) * 100.0 / 32.0
                        );
                    }
                }
            },
            |_, _, _| {},
        );
    }

    #[test]
    fn desktop_history_summary_matches_the_approved_run() {
        let Results::ProbeHistory(study) = Results::run(Config {
            stage: Stage::ProbeHistory,
            ..Config::default()
        })
        .unwrap() else {
            panic!("expected the history-of-control study");
        };
        assert_eq!(number(study.pooled(0, 0)), "100.00");
        assert_eq!(number(study.pooled(1, 0)), "45.98");
        assert_eq!(number(study.pooled(0, 1)), "87.32");
        assert_eq!(number(study.pooled(1, 1)), "50.01");
    }

    #[test]
    fn desktop_probing_summary_matches_the_archived_transfer_run() {
        let Results::Probing(study) = Results::run(Config {
            stage: Stage::ActiveProbing,
            ..Config::default()
        })
        .unwrap() else {
            panic!("expected the active probing study");
        };
        assert_eq!(
            study.means.map(|arm| number(arm[0])),
            ["100.00", "98.73", "50.00"]
        );
        assert_eq!(
            study.means.map(|arm| number(arm[1])),
            ["87.45", "51.52", "50.00"]
        );
    }

    #[test]
    fn desktop_default_loads_all_four_new_seed_conditions() {
        let Results::Validation(sweeps) = Results::run(Config {
            stage: Stage::Validation,
            seed: VALIDATION_FIRST_SEED,
            seeds: VALIDATION_SEEDS,
            ..Config::default()
        })
        .unwrap() else {
            panic!("expected the new-seed validation");
        };
        assert_eq!(sweeps.len(), BaitTiming::ALL.len());
        for (sweep, (timing, trap, early)) in sweeps.iter().zip([
            (BaitTiming::Original, "23.16", "1.95"),
            (BaitTiming::NutrientDelay, "22.88", "3.92"),
            (BaitTiming::EarlierTrapDamage, "19.25", "2.05"),
            (BaitTiming::Shifted, "19.04", "4.12"),
        ]) {
            assert_eq!(sweep.timing, timing);
            assert_eq!(sweep.config.seeds().unwrap(), 3000..=3511);
            assert_eq!(sweep.controls.len(), 13);
            let count = sweep.config.seeds as f64;
            assert_eq!(number(sweep.m4.trap / count), trap);
            assert_eq!(number(sweep.m4.early / count), early);
        }
    }

    #[test]
    fn desktop_reproduces_both_stage_five_sweeps() {
        for (timing, expected) in [
            (
                BaitTiming::NutrientDelay,
                ["22.87", "3.99", "23.89", "3.99"],
            ),
            (
                BaitTiming::EarlierTrapDamage,
                ["19.25", "2.11", "25.64", "2.42"],
            ),
        ] {
            let sweep = Sweep::run(Config {
                isolated_timing: timing,
                ..original_config(Stage::IsolatedTiming)
            })
            .unwrap();
            let count = sweep.config.seeds as f64;
            let six_ticks = &sweep.controls[FIXED_DWELL_TICKS - 1];
            assert_eq!(
                [
                    number(sweep.m4.trap / count),
                    number(sweep.m4.early / count),
                    number(six_ticks.trap / count),
                    number(six_ticks.early / count),
                ],
                expected
            );
        }
    }

    #[test]
    fn desktop_reproduces_stage_four() {
        let sweep = Sweep::run(original_config(Stage::ShiftedSweep)).unwrap();
        let count = sweep.config.seeds as f64;
        assert_eq!(number(sweep.m4.trap / count), "19.19");
        assert_eq!(number(sweep.m4.early / count), "4.16");
        let six_ticks = &sweep.controls[FIXED_DWELL_TICKS - 1];
        assert_eq!(number(six_ticks.trap / count), "25.97");
        assert_eq!(number(six_ticks.early / count), "3.81");
    }

    #[test]
    fn desktop_sweep_includes_the_archived_six_tick_control() {
        let sweep = Sweep::run(original_config(Stage::Sweep)).unwrap();
        assert_eq!(sweep.controls.len(), 13);
        let control = &sweep.controls[FIXED_DWELL_TICKS - 1];
        let count = sweep.config.seeds as f64;
        assert_eq!(number(control.trap / count), "23.78");
        assert_eq!(number(control.early / count), "2.49");
        assert_eq!(number(sweep.m4.trap / count), "23.20");
        assert_eq!(number(sweep.m4.early / count), "2.02");
    }

    #[test]
    fn desktop_reproduces_stage_two() {
        let study = Study::run(original_config(Stage::FixedDwell)).unwrap();
        let (control, m4) = study.means(|row| &row.pair, trap_share);
        assert_eq!(study.rows.len(), 512);
        assert_eq!(number(control), "23.78");
        assert_eq!(number(m4), "23.20");
        let (control, m4) = study.means(|row| &row.pair, early_rate);
        assert_eq!(number(control), "2.49");
        assert_eq!(number(m4), "2.02");
    }

    #[test]
    fn desktop_reproduces_stage_one() {
        let study = Study::run(original_config(Stage::Reactive)).unwrap();
        let (reactive, m4) = study.means(|row| &row.pair, trap_share);
        assert_eq!(study.rows.len(), 512);
        assert_eq!(number(reactive), "70.21");
        assert_eq!(number(m4), "23.20");
        assert!(
            study.rows.iter().all(|row| {
                row.common.reactive.ticks_alive == row.common.reactive_m4.ticks_alive
            })
        );
    }
}
