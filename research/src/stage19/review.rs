//! Render a local review from completed, verified Stage 19 tables.
use super::*;
pub(crate) fn write(out: &Path) -> Result {
    let validation = fs::read_to_string(out.join("verification.txt"))?;
    let ledger = fs::read_to_string(out.join("ledger-audit.txt"))?;
    let mut ci = BTreeMap::new();
    rows(out.join("intervals.csv"), |_, r| {
        ci.insert(
            r[..4].join(","),
            [4, 5, 6].map(|j| r[j].parse::<f64>().unwrap()),
        );
    })?;
    let fmt = |x, arm: &str, m: &str| {
        let [e, l, h] = ci[&format!("2,{x},{arm},{m}")];
        format!("{e:.3} [{l:.3}, {h:.3}]")
    };
    let mut f = output(&out.join("REVIEW.md"))?;
    writeln!(
        f,
        "# Stage 19 · Exploratory retrospective results for review\n\nSwitching the frozen timing controller increased switching in real reversal and in sham. The larger absolute increase in reversal improved the difference between the world-specific rates. False switches rose from a low baseline, reducing the share of switches that occurred in reversal. Stage 18's failed sham safeguard still determines its confirmatory interpretation.\n\nAll results use existing Stage 18 records. There are 131,072 assigned root/resource combinations per prefix, including collapse, or 262,144 prefix assignments combined. Brackets give pointwise paired 95% intervals from 10,000 whole-panel draws. Arm 0 continues the original, arm 1 switches family, arm 2 uses an independent same-family replacement and arm 3 an independent cross-family replacement. Each contrast subtracts the comparator from the replacement."
    )?;
    writeln!(
        f,
        "\n## Pooled arm levels and changes\n\nR and S are reversal and sham switch percentages. U averages them, D subtracts S from R. Q is the percentage of switches associated with a real reversal. Q depends on prevalence. Equal world weights apply here. At prevalence p the implied fraction is pR / [pR + (1−p)S], assuming transportable conditional rates.\n\n| Arm or contrast | R | S | U | D | Q | Signed |\n|---|---:|---:|---:|---:|---:|---:|"
    )?;
    for arm in ["arm0", "arm1", "arm2", "arm3", "1-0", "2-0", "3-0", "3-2"] {
        write!(f, "| {arm} |")?;
        for m in ["R", "S", "U", "D", "Q", "signed"] {
            write!(f, " {} |", fmt(2, arm, m))?;
        }
        writeln!(f)?;
    }
    writeln!(
        f,
        "\n## Paired history effects\n\n| Contrast | History | U | D | Q | Signed |\n|---|---|---:|---:|---:|---:|"
    )?;
    for arm in ["1-0", "2-0", "3-0", "3-2"] {
        for (x, name) in [(0, "A"), (1, "H"), (3, "A effect minus H effect")] {
            write!(f, "| {arm} | {name} |")?;
            for m in ["U", "D", "Q", "signed"] {
                write!(f, " {} |", fmt(x, arm, m))?;
            }
            writeln!(f)?;
        }
    }
    writeln!(
        f,
        "\nThe 3−2 signed contrast is near zero when pooled. The direct history interaction is positive: the independent cross-family replacement compared more favorably with the same-family replacement on A-built histories. This retrospective contrast uses paired histories and accounts for cancellation. The Stage 18 pooled signed-score equivalence margin does not establish within-history equivalence.\n\n## World-specific events and registered scores\n\nBoth tables below compare arm 0 (rows) with arm 1 (columns), pooled across prefixes. Counts include all assignments. Event state 0 means neither qualifies, 1 reversal only, 2 sham only and 3 both. The signed score additionally requires an assessable, strict-old opposite world. The statuses and ledger retain unavailable outcomes separately from observed persistence."
    )?;
    let mut cells = BTreeMap::new();
    rows(out.join("transitions.csv"), |_, r| {
        if r[1..4] == ["2", "0", "1"] {
            cells.insert((r[0].to_string(), int(r[4]), int(r[5])), n(r[6]));
        }
    })?;
    for (name, domain) in [("switch", 0..4), ("score", -1..2)] {
        write!(f, "\n| {name} |")?;
        for j in domain.clone() {
            write!(f, " {j} |")?;
        }
        write!(f, "\n|---|")?;
        for _ in domain.clone() {
            write!(f, "---:|")?;
        }
        writeln!(f)?;
        for i in domain.clone() {
            write!(f, "| {i} |")?;
            for j in domain.clone() {
                write!(f, " {} |", cells[&(name.to_owned(), i, j)])?;
            }
            writeln!(f)?;
        }
    }
    let mut reasons: BTreeMap<(usize, String), i64> = BTreeMap::new();
    rows(out.join("score-reconciliation.csv"), |_, r| {
        *reasons.entry((n(r[1]), r[5].to_owned())).or_default() +=
            i64::from(int(r[4])) * n(r[6]) as i64;
    })?;
    writeln!(
        f,
        "\nFor each arm, the following signed counts reconcile D minus the registered score. A reversal-only event contributes +1 to this gap when its sham twin cannot supply strict old; a sham-only event contributes −1 under the mirror condition. Both-event and neither-event patterns have zero gap. Divide counts by 262,144 and multiply by 100 for points.\n\n| Arm | Opposite dead | Opposite tie | Opposite strict new without qualifying visit | Total |\n|---|---:|---:|---:|---:|"
    )?;
    for a in 0..4 {
        let v = [
            "opposite dead",
            "opposite tie",
            "opposite strict new without qualifying visit",
        ]
        .map(|r| *reasons.get(&(a, r.to_string())).unwrap_or(&0));
        writeln!(
            f,
            "| {a} | {} | {} | {} | {} |",
            v[0],
            v[1],
            v[2],
            v.iter().sum::<i64>()
        )?;
    }
    writeln!(
        f,
        "\n## Encounters, resources and availability\n\nSelected transitions below use reversal-world records from arm 0 to arm 1, pooled across both histories. The full table includes every observed cell and both worlds. Means use the indicated cell count, with first-feedback latency conditional on a completed new-site observation. Energy is measured in reserve units.\n\n| Transition | Arm | N | Initial energy | Initial tokens | New ordinary | New redirected | Completed alternative feedback (n) | First feedback offset | Charges | End tokens | Alive at +48 (%) |\n|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|"
    )?;
    let mut sub = Groups::new();
    rows(out.join("encounters.csv"), |_, r| {
        if r[1..4] == ["0", "1", "0"] && r[5] == "0" && ["1", "3"].contains(&r[4]) {
            let v: Vec<_> = r[7..].iter().map(|s| s.parse().unwrap()).collect();
            sum_group(&mut sub, format!("{} {}", r[4], r[6]), &v);
        }
    })?;
    for (k, v) in sub {
        let (p, a) = k.split_once(' ').unwrap();
        let mean = |j: usize| v[j] as f64 / v[0] as f64;
        writeln!(
            f,
            "| 0 → {p} | {a} | {} | {:.2} | {:.2} | {:.2} | {:.2} | {} | {:.2} | {:.2} | {:.2} | {:.2} |",
            v[0],
            mean(1),
            mean(2),
            mean(8),
            mean(9),
            v[17],
            v[16] as f64 / v[17] as f64,
            mean(11),
            mean(13),
            100. * mean(14)
        )?;
    }
    writeln!(
        f,
        "\nFor the 1−0 comparison, this sensitivity analysis conditions on whether counts of completed new-marker ordinary and redirected encounters match in both worlds. Counts of zero qualify as equal. Exposure changes after the handoff, and survival determines how many observations can be delivered. These are selected descriptive groups.\n\n| Prefix | Equal in both worlds | Assigned support | D change [95% interval] |\n|---|---|---:|---:|"
    )?;
    let mut exposure = Vec::new();
    rows(out.join("conditional-intervals.csv"), |_, r| {
        if r[1..3] == ["0", "1"] && r[4] == "D" {
            exposure.push((
                n(r[0]),
                n(r[3]),
                n(r[6]),
                [7, 8, 9].map(|i| r[i].parse::<f64>().unwrap()),
            ));
        }
    })?;
    for (x, e, n, [v, l, h]) in exposure {
        writeln!(
            f,
            "| {} | {} | {n} | {v:.3} [{l:.3}, {h:.3}] |",
            ["A", "H"][x],
            e == 1
        )?;
    }
    writeln!(
        f,
        "\n## Verification and limits\n\n{}\n{}\nThe stored totals matched for every assessable equal-count comparison. The architecture shares the ordinary learner and frozen readout. The positive D contrasts concern how full continuations change encounters and outcomes. The identical-evidence check verifies the implementation on the trace sample. Post-handoff first disagreement is available against arm 0 only. A direct 3−2 disagreement time cannot be reconstructed from those entries.\n\n[Paired intervals](intervals.csv) · [Complete transitions](transitions.csv) · [Statuses](status-transitions.csv) · [Encounter profiles](encounters.csv) · [Equal-exposure intervals](conditional-intervals.csv) · [Disagreement coverage](first-disagreement.csv) · [Input hashes](inventory.csv)",
        validation.trim(),
        ledger.trim()
    )?;
    f.flush()?;
    Ok(())
}
