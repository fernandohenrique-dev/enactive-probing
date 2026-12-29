use std::{
    env,
    io::{self, Write},
    num::NonZeroUsize,
    process::ExitCode,
};

use embodied_mind_rust::{
    BaitTiming, Episode, MAX_TICKS, Pair, Policy, SWEEP_MAX_DWELL, Scenario, VALIDATION_FIRST_SEED,
    VALIDATION_SEEDS, run_episode, run_fixed_dwell_episode, run_fixed_dwell_pair, run_pair,
};

use embodied_mind_rust::probing;

mod discovery_csv;
mod pulse_csv;
mod revisit_csv;

const HELP: &str = "Embodied Mind — delayed-bait arena

Stage 18: embodied-mind-rust --stage 18 --output NEW_DIRECTORY
Stage 20: embodied-mind-rust --stage 20 --benchmark|--collect TABLE_DIRECTORY NEW_DIRECTORY
Stage 21: embodied-mind-rust --stage 21 --benchmark|--collect TABLE_DIRECTORY NEW_DIRECTORY
Stage 17: embodied-mind-rust --stage 17 --output NEW_DIRECTORY
Stage 16: embodied-mind-rust --stage 16 --output NEW_DIRECTORY
Stage 15: embodied-mind-rust --stage 15 --output NEW_DIRECTORY
Stage 14: embodied-mind-rust --stage 14 --output NEW_DIRECTORY

Usage: embodied-mind-rust [--stage N] [--timing CONDITION] [--dwell N] [--acquisition] [--seed N] [--seeds N] [--ticks N]

  --stage N  Reactive (1, default), fixed dwell (2), shifted timing (4), isolated timing (5), all four conditions and timers (6), active probing (7), history-relative probe choice (8), contingency reversal (9), self-directed reversal (10), revisiting alternatives (11), matched command and pulse (12), or command coverage (13).
  --acquisition  Write the Stage 8 or 9 acquisition audit, or the Stage 10–13 online audit.
  --diagnostics  Write Stage 10 per-block probe counts and first-visit summaries or Stage 12 or 13 matched audit.
  --trace-seed N  With an audit export in Stages 10–13, trace one approved root instead of the audit sample.
  --timing   Stage 5 condition: nutrient-delay or earlier-trap-damage.
  --dwell N  Override the dwell limit in Stages 2, 4, and 5. Use 1 to 10,000 contact ticks.
  --seed N   First seed, a non-negative integer (default: 5000 in Stage 7, 3000 in Stage 6, 1001 otherwise).
  --seeds N  Number of consecutive seeds, from 1 to 1,000 (default: 512 in Stages 6 and 7, 1 otherwise).
  --ticks N  Ticks per episode, from 1 to 10,000 (default: 120).
             Stages 8 through 13 use fixed, approved seed ranges and timing.
  --help     Show this help.

Writes paired CSV results. Stage 6 writes one row per seed, condition, and dwell limit.
Deltas are calculated as Reactive + M4 minus the selected control.
";

const METRICS: [&str; 9] = [
    "final_energy",
    "energy_sum",
    "collapse_tick",
    "trap_ticks",
    "nutrient_encounters",
    "early_nutrient_departures",
    "censored_nutrient_encounters",
    "nutrient_payments",
    "interruptions",
];

struct Options {
    sweep: bool,
    probing: bool,
    probe_history: bool,
    reversal: bool,
    revisit: bool,
    coverage: bool,
    pulse: Option<pulse_csv::Mode>,
    trace_root: Option<u64>,
    discovery: Option<discovery_csv::Output>,
    acquisition: bool,
    fixed_dwell: bool,
    timing: BaitTiming,
    dwell_override: Option<NonZeroUsize>,
    seed: u64,
    seeds: u64,
    ticks: usize,
}

fn parse_options() -> Result<Option<Options>, String> {
    let mut options = Options {
        sweep: false,
        probing: false,
        probe_history: false,
        reversal: false,
        revisit: false,
        coverage: false,
        pulse: None,
        trace_root: None,
        discovery: None,
        acquisition: false,
        fixed_dwell: false,
        timing: BaitTiming::Original,
        dwell_override: None,
        seed: 1001,
        seeds: 1,
        ticks: 120,
    };
    let mut stage = 1;
    let mut seed = None;
    let mut seeds = None;
    let mut ticks_supplied = false;
    let mut isolated_timing = None;
    let mut diagnostics = false;
    let mut trace_seed = None;
    let mut args = env::args().skip(1);
    while let Some(flag) = args.next() {
        if flag == "--help" || flag == "-h" {
            return Ok(None);
        }
        if flag == "--acquisition" {
            options.acquisition = true;
            continue;
        }
        if flag == "--diagnostics" {
            diagnostics = true;
            continue;
        }
        if flag == "--timing" {
            isolated_timing = Some(match args.next().as_deref() {
                Some("nutrient-delay") => BaitTiming::NutrientDelay,
                Some("earlier-trap-damage") => BaitTiming::EarlierTrapDamage,
                _ => return Err("--timing requires nutrient-delay or earlier-trap-damage".into()),
            });
            continue;
        }
        if !matches!(
            flag.as_str(),
            "--stage" | "--dwell" | "--seed" | "--seeds" | "--ticks" | "--trace-seed"
        ) {
            return Err(format!("unknown option: {flag}"));
        }
        let value = args
            .next()
            .and_then(|arg| arg.parse::<u64>().ok())
            .ok_or_else(|| format!("{flag} requires a non-negative integer"))?;
        match flag.as_str() {
            "--stage" if matches!(value, 1 | 2 | 4..=13) => stage = value,
            "--trace-seed" => trace_seed = Some(value),
            "--dwell" if (1..=MAX_TICKS as u64).contains(&value) => {
                options.dwell_override = NonZeroUsize::new(value as usize);
            }
            "--seed" => seed = Some(value),
            "--seeds" if (1..=1000).contains(&value) => seeds = Some(value),
            "--ticks" if (1..=MAX_TICKS as u64).contains(&value) => {
                options.ticks = value as usize;
                ticks_supplied = true;
            }
            _ => return Err(format!("value out of range for {flag}: {value}")),
        }
    }
    options.timing = match (stage, isolated_timing) {
        (5, Some(timing)) => timing,
        (5, None) => return Err("--stage 5 requires --timing".into()),
        (_, Some(_)) => return Err("--timing requires --stage 5".into()),
        (4, None) => BaitTiming::Shifted,
        (_, None) => BaitTiming::Original,
    };
    options.sweep = stage == 6;
    options.probing = stage == 7;
    options.probe_history = stage == 8;
    options.reversal = stage == 9;
    if options.acquisition && !matches!(stage, 8..=13) {
        return Err("--acquisition requires --stage 8 through 13".into());
    }
    if diagnostics && (!matches!(stage, 10 | 12 | 13) || options.acquisition) {
        return Err("--diagnostics requires Stage 10, 12 or 13 and its own export".into());
    }
    if let Some(root) = trace_seed {
        let first = if stage == 13 {
            probing::discovery::revisit::pulse::coverage::FIRST
        } else if stage == 12 {
            probing::discovery::revisit::pulse::FIRST
        } else if stage == 11 {
            probing::discovery::revisit::FIRST
        } else {
            probing::discovery::FIRST_ROOT
        };
        let end = first + probing::discovery::BLOCKS as u64;
        if !(matches!(stage, 10..=13) && options.acquisition || stage >= 12 && diagnostics)
            || !(first..end).contains(&root)
        {
            return Err(format!(
                "--trace-seed requires an audit export and a root from {first} through {}",
                end - 1
            ));
        }
    }
    options.coverage = stage == 13;
    if stage >= 12 {
        options.pulse = Some(if diagnostics {
            pulse_csv::Mode::Matched
        } else if options.acquisition {
            pulse_csv::Mode::Online
        } else {
            pulse_csv::Mode::Summary
        });
    }
    options.revisit = stage == 11;
    options.trace_root = trace_seed;
    if stage == 10 {
        options.discovery = Some(match (options.acquisition, diagnostics) {
            (true, _) => discovery_csv::Output::Trace(trace_seed),
            (_, true) => discovery_csv::Output::Diagnostics,
            _ => discovery_csv::Output::Assays,
        });
    }
    if matches!(stage, 8..=13) && (seed.is_some() || seeds.is_some() || ticks_supplied) {
        return Err(format!(
            "Stage {stage} uses the approved seed ranges and fixed timing"
        ));
    }
    options.fixed_dwell = stage != 1;
    let (default_seed, default_count) = match stage {
        6 => (VALIDATION_FIRST_SEED, VALIDATION_SEEDS),
        7 => (probing::FIRST_TRANSFER_SEED, probing::DEFAULT_SEED_PAIRS),
        _ => (1001, 1),
    };
    options.seed = seed.unwrap_or(default_seed);
    options.seeds = seeds.unwrap_or(default_count as u64);
    if options.dwell_override.is_some() && !matches!(stage, 2 | 4 | 5) {
        return Err("--dwell requires --stage 2, 4, or 5".into());
    }
    if options.probing {
        if ticks_supplied {
            return Err("Stage 7 uses fixed probe and feedback timing".into());
        }
        probing::Config {
            first_transfer_seed: options.seed,
            seed_pairs: options.seeds as usize,
        }
        .validate()?;
    }
    options
        .seed
        .checked_add(options.seeds - 1)
        .ok_or("the seed sequence exceeds the maximum 64-bit unsigned integer")?;
    Ok(Some(options))
}

fn write_metrics(out: &mut impl Write, episode: &Episode) -> io::Result<()> {
    write!(out, ",{},{},", episode.final_energy, episode.energy_sum)?;
    if let Some(tick) = episode.collapse_tick {
        write!(out, "{tick}")?;
    }
    write!(
        out,
        ",{},{},{},{},{},{}",
        episode.trap_ticks,
        episode.nutrient_encounters,
        episode.early_departures,
        episode.censored_nutrient_encounters,
        episode.nutrient_payments,
        episode.m4_interruptions + episode.fixed_dwell_departures,
    )
}

fn write_header(out: &mut impl Write, control: &str) -> io::Result<()> {
    write!(out, "seed,ticks")?;
    for policy in [control, "m4"] {
        for metric in METRICS {
            write!(out, ",{policy}_{metric}")?;
        }
    }
    writeln!(
        out,
        ",delta_energy_sum,delta_trap_ticks,delta_early_nutrient_departures,{control}_ticks_alive,m4_ticks_alive"
    )
}

fn write_comparison(
    out: &mut impl Write,
    scenario: &Scenario,
    control: &Episode,
    m4: &Episode,
) -> io::Result<()> {
    write!(out, "{},{}", scenario.seed(), scenario.ticks())?;
    write_metrics(out, control)?;
    write_metrics(out, m4)?;
    writeln!(
        out,
        ",{},{},{},{},{}",
        m4.energy_sum as i64 - control.energy_sum as i64,
        m4.trap_ticks as i64 - control.trap_ticks as i64,
        m4.early_departures as i64 - control.early_departures as i64,
        control.ticks_alive,
        m4.ticks_alive,
    )
}

fn write_sweep(out: &mut impl Write, options: Options) -> io::Result<()> {
    write!(out, "condition,dwell_ticks,")?;
    write_header(out, "fixed_dwell")?;
    for offset in 0..options.seeds {
        for timing in BaitTiming::ALL {
            let scenario = Scenario::with_timing(options.seed + offset, options.ticks, timing)
                .map_err(io::Error::other)?;
            let m4 = run_episode(&scenario, Policy::ReactiveM4);
            for dwell in 1..=SWEEP_MAX_DWELL {
                let control = run_fixed_dwell_episode(&scenario, NonZeroUsize::new(dwell).unwrap());
                write!(out, "{},{dwell},", timing.id())?;
                write_comparison(out, &scenario, &control, &m4)?;
            }
        }
    }
    out.flush()
}

fn write_probing(out: &mut impl Write, options: Options) -> io::Result<()> {
    let mut trials = Vec::new();
    probing::run(
        probing::Config {
            first_transfer_seed: options.seed,
            seed_pairs: options.seeds as usize,
        },
        |trial| trials.push(trial),
    )
    .map_err(io::Error::other)?;
    write_trial_records(out, trials)
}

fn write_probe_history(out: &mut impl Write, acquisition: bool) -> io::Result<()> {
    if acquisition {
        let mut records = Vec::new();
        probing::history::acquisition_records(|row| records.push(row));
        writeln!(
            out,
            "training_seed,transfer_seed,exposure,position,marker,informative_marker,donor_direction,replay_direction,shadow_direction,flipped,polarity,shared_probe_cost,shared_pulse,shared_payout"
        )?;
        for row in records {
            writeln!(
                out,
                "{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                row.training_seed,
                row.transfer_seed,
                row.exposure,
                row.position,
                row.marker,
                row.informative_marker,
                row.donor_direction,
                row.replay_direction,
                row.shadow_direction,
                row.flipped,
                row.polarity,
                row.probe_cost,
                row.pulse,
                row.payout,
            )?;
        }
        return out.flush();
    }

    let mut trials = Vec::new();
    probing::history::run(|trial| trials.push(trial));
    write_trial_records(out, trials)
}

fn write_trial_records(out: &mut impl Write, trials: Vec<probing::Trial>) -> io::Result<()> {
    writeln!(
        out,
        "training_seed,transfer_seed,bout,arm,left_position,right_position,marker_on_left,marker_0_food,marker_1_food,informative_marker,chosen_marker,chosen_position,probe_direction,pulse,chosen_food,stay,decision_tick,feedback_tick,net_energy"
    )?;
    for trial in trials {
        writeln!(
            out,
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            trial.training_seed,
            trial.transfer_seed,
            trial.bout,
            trial.arm.id(),
            trial.left_position,
            trial.right_position,
            trial.marker_on_left,
            usize::from(trial.food_by_marker[0]),
            usize::from(trial.food_by_marker[1]),
            trial.informative_marker,
            trial.chosen_marker,
            trial.chosen_position,
            trial.direction,
            trial.pulse,
            usize::from(trial.food),
            usize::from(trial.stayed),
            probing::DECISION_TICK,
            probing::FIRST_PAYOUT_TICK,
            trial.net_energy
        )?;
    }
    out.flush()
}

fn write_reversal(out: &mut impl Write, acquisition: bool) -> io::Result<()> {
    let mut result = Ok(());
    if acquisition {
        writeln!(
            out,
            "training_seed,assay_seed,condition,direction,old_marker,new_marker,exposure,position,marker,controlled_marker,donor_direction,replay_direction,shadow_direction,flipped,polarity,shared_probe_cost,shared_pulse,shared_payout"
        )?;
        probing::reversal::acquisition_records(|exposure| {
            let pair = exposure.design;
            let row = exposure.row;
            if result.is_ok() {
                result = writeln!(
                    out,
                    "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                    pair.training_seed,
                    pair.assay_seed,
                    pair.condition.id(),
                    pair.direction(),
                    pair.old_marker,
                    pair.new_marker(),
                    exposure.exposure,
                    row.position,
                    row.marker,
                    row.informative_marker,
                    row.donor_direction,
                    row.replay_direction,
                    row.shadow_direction,
                    row.flipped,
                    row.polarity,
                    row.probe_cost,
                    row.pulse,
                    row.payout,
                );
            }
        });
    } else {
        writeln!(
            out,
            "training_seed,assay_seed,condition,direction,old_marker,new_marker,update_exposures,bout,arm,left_position,right_position,marker_on_left,marker_0_food,marker_1_food,chosen_marker,chosen_position,probe_direction,pulse,chosen_food,stay,decision_tick,feedback_tick,net_energy"
        )?;
        probing::reversal::run(|row| {
            let pair = row.design;
            if result.is_ok() {
                result = writeln!(
                    out,
                    "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                    pair.training_seed,
                    pair.assay_seed,
                    pair.condition.id(),
                    pair.direction(),
                    pair.old_marker,
                    pair.new_marker(),
                    row.checkpoint,
                    row.bout,
                    row.arm.id(),
                    row.positions[0],
                    row.positions[1],
                    row.marker_on_left,
                    usize::from(row.food_by_marker[0]),
                    usize::from(row.food_by_marker[1]),
                    row.chosen_marker,
                    row.chosen_position(),
                    row.direction,
                    row.pulse,
                    usize::from(row.food_by_marker[row.chosen_marker]),
                    usize::from(row.stayed),
                    probing::DECISION_TICK,
                    probing::FIRST_PAYOUT_TICK,
                    row.net_energy,
                );
            }
        });
    }
    result?;
    out.flush()
}

fn write_pairs(out: &mut impl Write, options: Options) -> io::Result<()> {
    if let Some(mode) = options.pulse {
        if options.coverage {
            return pulse_csv::coverage(out, mode, options.trace_root);
        }
        return pulse_csv::write(out, mode, options.trace_root);
    }
    if options.revisit {
        return revisit_csv::write(out, options.acquisition, options.trace_root);
    }
    if let Some(output) = options.discovery {
        return discovery_csv::write(out, output);
    }
    if options.reversal {
        return write_reversal(out, options.acquisition);
    }
    if options.probe_history {
        return write_probe_history(out, options.acquisition);
    }
    if options.probing {
        return write_probing(out, options);
    }
    if options.sweep {
        return write_sweep(out, options);
    }
    let control = if options.fixed_dwell {
        "fixed_dwell"
    } else {
        "reactive"
    };
    write_header(out, control)?;

    for offset in 0..options.seeds {
        let scenario = Scenario::with_timing(options.seed + offset, options.ticks, options.timing)
            .map_err(io::Error::other)?;
        let pair = if let Some(dwell) = options.dwell_override {
            Pair {
                reactive: run_fixed_dwell_episode(&scenario, dwell),
                reactive_m4: run_episode(&scenario, Policy::ReactiveM4),
            }
        } else if options.fixed_dwell {
            run_fixed_dwell_pair(&scenario)
        } else {
            run_pair(&scenario)
        };
        write_comparison(out, &scenario, &pair.reactive, &pair.reactive_m4)?;
    }
    out.flush()
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.len() == 6 && args[..3] == ["--stage", "20", "--visit-replay"] {
        use probing::discovery::revisit::pulse::viability::trajectory::attribution::maintenance::handoff::temporal::gaps;
        return match gaps::run(args[3].as_ref(), args[4].as_ref(), args[5].as_ref()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("{e}");
                ExitCode::FAILURE
            }
        };
    }
    if args.len() == 5 && args[0] == "--stage" && matches!(args[1].as_str(), "20" | "21") {
        use probing::discovery::revisit::pulse::viability::trajectory::attribution::maintenance::handoff::temporal;
        let run = if args[1] == "21" {
            temporal::contact::run
        } else {
            temporal::run
        };
        return match run(&args[2], args[3].as_ref(), args[4].as_ref()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("{e}");
                ExitCode::FAILURE
            }
        };
    }
    if args.len() == 5 && args[..3] == ["--stage", "18", "--replay"] {
        use probing::discovery::revisit::pulse::viability::trajectory::attribution::maintenance::handoff::replay;
        return match replay::run(args[3].as_ref(), args[4].as_ref()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("{error}");
                ExitCode::FAILURE
            }
        };
    }
    if args.len() == 4
        && args[0] == "--stage"
        && matches!(args[1].as_str(), "14" | "15" | "16" | "17" | "18")
        && args[2] == "--output"
    {
        use probing::discovery::revisit::pulse::viability;
        let run = if args[1] == "18" {
            viability::trajectory::attribution::maintenance::handoff::run
        } else if args[1] == "17" {
            viability::trajectory::attribution::maintenance::run
        } else if args[1] == "16" {
            viability::trajectory::attribution::run
        } else if args[1] == "15" {
            viability::trajectory::run
        } else {
            viability::run
        };
        return match run(std::path::Path::new(&args[3])) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("{e}");
                ExitCode::FAILURE
            }
        };
    }
    let result = match parse_options() {
        Ok(Some(options)) => write_pairs(&mut io::BufWriter::new(io::stdout().lock()), options),
        Ok(None) => io::stdout().lock().write_all(HELP.as_bytes()),
        Err(error) => {
            eprintln!("{error}. Use --help.");
            return ExitCode::from(2);
        }
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
