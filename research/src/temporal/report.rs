//! Render estimates from the verified public tables without recomputing inference.
use super::*;
use std::collections::BTreeMap;
type Key = (String, String, String);
pub(super) fn run(analysis: &Path, mechanisms: &Path, dest: &Path) -> Result {
    let mut estimates = BTreeMap::<Key, [f64; 5]>::new();
    rows(analysis.join("intervals.csv"), |_, r| {
        estimates.insert(
            (r[0].into(), r[1].into(), r[2].into()),
            std::array::from_fn(|i| r[i + 3].parse().unwrap()),
        );
    })?;
    let get = |group: &str, arm: &str, metric: &str| {
        estimates[&(group.into(), arm.into(), metric.into())]
    };
    let mut f = output(dest)?;
    writeln!(
        f,
        "# Stage 20 numerical results\n\nEach schedule has 524,288 assigned reversal–sham pairs. Percentages use all assignments except Q, whose denominator is the observed switches across both worlds.\n\n## Recognition, responsiveness and viability at matched entry\n\n| Schedule | R (%) | S (%) | D (points) | U (%) | Q (%) | Signed (points) | Alive +48 R/S (%) | Mean lifetime R/S (% horizon) |\n|---|---:|---:|---:|---:|---:|---:|---:|---:|"
    )?;
    for arm in ["E", "I", "J", "unrestricted"] {
        let [r, s, d, u, q, signed, ar, as_, lr, ls] = [
            "R",
            "S",
            "D",
            "U",
            "Q",
            "signed",
            "survival_R",
            "survival_S",
            "lifetime_R",
            "lifetime_S",
        ]
        .map(|m| get("pooled", arm, m)[0]);
        writeln!(
            f,
            "| {arm} | {r:.3} | {s:.3} | {d:.3} | {u:.3} | {q:.3} | {signed:.3} | {ar:.3} / {as_:.3} | {lr:.3} / {ls:.3} |"
        )?;
    }
    writeln!(
        f,
        "\n## Registered contrasts\n\nDifferences are percentage points. Regularity is E minus the mean of I and J. Ordering is I minus J. Brackets give the 99.6875% whole-panel intervals adjusted across both contrasts and all eight measures.\n\n| Measure | Regularity | Ordering |\n|---|---:|---:|"
    )?;
    for m in [
        "D",
        "R",
        "S",
        "U",
        "survival_R",
        "survival_S",
        "lifetime_R",
        "lifetime_S",
    ] {
        write!(f, "| {m} |")?;
        for c in ["regularity", "ordering"] {
            let [v, _, _, l, h] = get("pooled", c, m);
            write!(f, " {v:+.3} [{l:+.3}, {h:+.3}] |")?;
        }
        writeln!(f)?;
    }
    writeln!(
        f,
        "\n## Secondary discrimination estimates\n\nBrackets give pointwise 95% intervals. The first four rows identify the history builder followed by the fixed incoming controller. The final controller contrast subtracts the A timing effect from the H timing effect.\n\n| Group | Regularity | Ordering |\n|---|---:|---:|"
    )?;
    for g in [
        "AA",
        "AH",
        "HA",
        "HH",
        "old_A",
        "old_B",
        "incoming_H_minus_A",
    ] {
        write!(f, "| {g} |")?;
        for c in ["regularity", "ordering"] {
            let [v, l, h, _, _] = get(g, c, "D");
            write!(f, " {v:+.3} [{l:+.3}, {h:+.3}] |")?;
        }
        writeln!(f)?;
    }
    let mut ratios = BTreeMap::new();
    rows(mechanisms.join("encounter-rates.csv"), |_, r| {
        ratios.insert(
            (n(r[0]), n(r[1]), r[2].to_owned()),
            (
                r[3].parse::<i64>().unwrap(),
                r[4].parse::<i64>().unwrap(),
                r[5].parse::<f64>().unwrap(),
            ),
        );
    })?;
    writeln!(
        f,
        "\n## Opportunity, exposure and survival\n\nAvailable offers require positive reserve and a token before debit. Accepted redirects include fatal debit attempts. First-feedback means use only assignments with completed new-marker feedback within 48 bouts. The unrestricted arm grants access at all 48 decisions.\n\n| Arm and world | Planned | Available | Accepted | Redirect feedback / attempts | Completed new, ordinary / redirected | First feedback cases | Mean first offset | End collapses |\n|---|---:|---:|---:|---:|---:|---:|---:|---:|"
    )?;
    for (a, arm) in ["E", "I", "J", "unrestricted"].iter().enumerate() {
        for (w, world) in ["reversal", "sham"].iter().enumerate() {
            let val = |m: &str| ratios[&(a, w, m.to_owned())];
            let (available, planned, _) = val("available_per_planned");
            let (accepted, den, _) = val("accepted_per_available");
            assert_eq!(den, available);
            let (completed, attempts, _) = val("window_redirect_feedback_per_redirect");
            assert_eq!(attempts, accepted);
            let ordinary = val("completed_ordinary_new_per_assigned").0;
            let redirected = val("completed_redirect_new_per_assigned").0;
            let (_, observed, latency) = val("first_new_offset_given_observed_48");
            let (survived, all, _) = val("end_alive_per_assigned");
            writeln!(
                f,
                "| {arm}, {world} | {planned} | {available} | {accepted} | {completed} / {attempts} | {ordinary} / {redirected} | {observed} | {latency:.2} | {} |",
                all - survived
            )?;
        }
    }
    f.flush()?;
    Ok(())
}
