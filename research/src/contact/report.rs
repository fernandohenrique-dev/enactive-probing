//! Read the portable summaries, check their denominators and render the study tables.
use super::*;
type Key = (String, String);
#[derive(Clone, Copy)]
struct Estimate {
    numerator: i64,
    support: i64,
    point: f64,
    lo: f64,
    hi: f64,
}
fn key(a: &str, m: &str) -> Key {
    (a.to_owned(), m.to_owned())
}
pub(super) fn render(src: &Path, dest: &Path) -> Result {
    let mut protected = BTreeMap::new();
    let mut levels = BTreeMap::new();
    rows(src.join("intervals.csv"), |_, r| {
        if r[0] == "pooled" {
            let values = [r[3], r[4], r[5]].map(|v| v.parse::<f64>().unwrap());
            levels.insert(key(r[1], r[2]), values);
            if r[6] != "NA" {
                protected.insert(
                    key(r[1], r[2]),
                    [values[0], r[6].parse().unwrap(), r[7].parse().unwrap()],
                );
            }
        }
    })?;
    assert_eq!(protected.len(), 30);
    let mut stats = BTreeMap::new();
    let mut assigned = 0;
    rows(src.join("secondary.csv"), |_, r| {
        assigned = n(r[5]) as i64;
        let value = Estimate {
            numerator: r[3].parse().unwrap(),
            support: r[4].parse().unwrap(),
            point: r[6].parse().unwrap(),
            lo: r[7].parse().unwrap(),
            hi: r[8].parse().unwrap(),
        };
        assert!(value.support <= assigned);
        if value.support > 0 {
            assert_eq!(value.point, value.numerator as f64 / value.support as f64);
        }
        assert!(
            stats
                .insert((r[0].to_string(), n(r[1]), r[2].to_string()), value)
                .is_none()
        );
    })?;
    assert!(matches!(assigned, 4096 | 524288));
    let get = |a: &str, w: usize, name: &str| stats[&(a.to_owned(), w, name.to_owned())];
    let mut counts = BTreeMap::<String, i64>::new();
    rows(src.join("counts.csv"), |_, r| {
        *counts
            .entry(format!("{},{},{}", r[0], r[1], r[2]))
            .or_default() += n(r[5]) as i64;
        if r[0] == "agreement" {
            *counts.entry(r[4].to_string()).or_default() += n(r[5]) as i64;
        }
    })?;
    let mut file = output(dest)?;
    writeln!(
        file,
        "# Stage 21 numerical results\n\nEach arm has {assigned} assigned pairs. The first letter governs permission through the first completed alternative feedback. The second governs the remaining window. E allows five boundary-relative slots and U allows every decision.\n\n## Assigned outcomes\n\nR and S are switch percentages in reversal and sham. D subtracts them and M averages them. Q is the percentage of all switches occurring in reversal under balanced prevalence. Lifetime is the mean percentage of the 4,096-bout horizon attempted.\n\n| Arm | R | S | D | M | Q | Signed | Alive +48 R / S | Lifetime R / S |\n|---|---:|---:|---:|---:|---:|---:|---:|---:|"
    )?;
    for arm in ARMS {
        let v = |m: &str| levels[&key(arm, m)][0];
        assert!((v("D") - (v("R") - v("S"))).abs() < 1e-10);
        assert!((v("M") * 2. - v("R") - v("S")).abs() < 1e-10);
        if v("M") > 0. {
            assert!((v("Q") - 50. - 25. * v("D") / v("M")).abs() < 1e-10);
        }
        for w in 0..2 {
            let x = |m: &str| get(arm, w, m);
            let num = |m: &str| x(m).numerator;
            assert_eq!(
                num("phase0_positions") + num("phase1_positions"),
                48 * assigned
            );
            assert_eq!(
                num("window_tokens_spent"),
                num("phase0_accepted") + num("phase1_accepted")
            );
            assert_eq!(
                num("phase0_ordinary_alt") + num("phase0_redirect_alt"),
                num("contact")
            );
            assert_eq!(
                num("phase1_ordinary_alt") + num("phase1_redirect_alt"),
                num("repeat_count")
            );
            assert_eq!(num("contact") + num("repeat_count"), num("cp3_feedback"));
            assert_eq!(
                num("end_survival") + num("death_debit") + num("death_settlement"),
                assigned
            );
            assert_eq!(num("contact"), x("first_offset_given_contact").support);
            assert_eq!(num("second_contact"), x("second_gap_given_second").support);
            assert_eq!(counts[&format!("first,{arm},{w}")], assigned);
            assert_eq!(counts[&format!("status,{arm},{w}")], assigned);
            assert_eq!(counts[&format!("repeats,{arm},{w}")], num("contact"));
            assert_eq!(counts[&format!("gap,{arm},{w}")], num("repeat_count"));
            assert_eq!(counts[&format!("preference,{arm},{w}")], 6 * assigned);
            assert_eq!(v(["R", "S"][w]), 100. * x("cp3_switch").point);
            assert_eq!(
                v(["survival_R", "survival_S"][w]),
                100. * x("cp3_alive").point
            );
            assert_eq!(
                v(["lifetime_R", "lifetime_S"][w]),
                100. * x("lifetime_bouts").point / 4096.
            );
        }
        let [r, s, d, m, q, signed, ar, as_, lr, ls] = [
            "R",
            "S",
            "D",
            "M",
            "Q",
            "signed",
            "survival_R",
            "survival_S",
            "lifetime_R",
            "lifetime_S",
        ]
        .map(v);
        writeln!(
            file,
            "| {arm} | {r:.3} | {s:.3} | {d:.3} | {m:.3} | {q:.3} | {signed:.3} | {ar:.3} / {as_:.3} | {lr:.3} / {ls:.3} |"
        )?;
    }
    let ci = |a: &str, m: &str| {
        let [point, lo, hi] = protected[&key(a, m)];
        format!("{point:+.3} [{lo:+.3}, {hi:+.3}]")
    };
    writeln!(
        file,
        "\n## All 30 protected comparisons\n\nDifferences are percentage points. Brackets give two-sided 99.8333% Bonferroni intervals from 100,000 paired whole-panel draws. Printed limits are rounded. Decisions use unrounded bounds.\n\n| Discrimination effect | Contrast | Estimate and adjusted interval |\n|---|---|---:|"
    )?;
    for (c, name) in [
        ("G", "Continued minus initial, EU − UE"),
        ("T", "Total, UU − EE"),
        ("B", "Initial, averaged"),
        ("C", "Continued, averaged"),
        ("J", "Interaction"),
        ("UE-EE", "Initial when continued E"),
        ("UU-EU", "Initial when continued U"),
        ("EU-EE", "Continued when initial E"),
        ("UU-UE", "Continued when initial U"),
    ] {
        writeln!(file, "| {name} | {c} | {} |", ci(c, "D"))?;
    }
    writeln!(
        file,
        "\n| Relative to EE | UE | EU | UU |\n|---|---:|---:|---:|"
    )?;
    for (m, name) in [
        ("R", "Reversal switching"),
        ("S", "Sham switching"),
        ("M", "Responsiveness"),
        ("survival_R", "Alive +48, reversal"),
        ("survival_S", "Alive +48, sham"),
        ("lifetime_R", "Lifetime, reversal"),
        ("lifetime_S", "Lifetime, sham"),
    ] {
        writeln!(
            file,
            "| {name} | {} | {} | {} |",
            ci("UE-EE", m),
            ci("EU-EE", m),
            ci("T", m)
        )?;
    }
    writeln!(
        file,
        "\n## From first feedback to continued exploration\n\nCounts use all assignments. Eligible means alive after feedback with at least one remaining token and one remaining decision. Second contact can follow an ordinary proposal even when tokens are exhausted. Repeat count is a mean per assigned case.\n\n| Arm | World | Contact | Survived contact | Later live decision | Eligible | Second contact | Repeats per assigned | End collapses |\n|---|---|---:|---:|---:|---:|---:|---:|---:|"
    )?;
    let worlds = ["reversal", "sham"];
    for arm in ARMS {
        for (w, world) in worlds.iter().enumerate() {
            let [c, l, h, e, s, end] = [
                "contact",
                "survived_contact",
                "later_live_decision",
                "contact_eligible",
                "second_contact",
                "end_survival",
            ]
            .map(|name| get(arm, w, name).numerator);
            writeln!(
                file,
                "| {arm} | {world} | {c} | {l} | {h} | {e} | {s} | {:.3} | {} |",
                get(arm, w, "repeat_count").point,
                assigned - end
            )?;
        }
    }
    writeln!(
        file,
        "\n## Energy and token use\n\nMeans per assigned case during the 48 positions. Charges include actual clipped base and surcharge debits. Contact belongs to the first phase. With no contact, all window charges accrue to the first phase.\n\n| Arm | World | Initial charges | Later charges | Initial tokens spent | Later tokens spent | Reserve at +48 |\n|---|---|---:|---:|---:|---:|---:|"
    )?;
    for arm in ARMS {
        for (w, world) in worlds.iter().enumerate() {
            let x = |m: &str| get(arm, w, m).point;
            let costs =
                |phase| x(&format!("phase{phase}_base")) + x(&format!("phase{phase}_surcharge"));
            assert_eq!(costs(0) + costs(1), x("window_charges"));
            writeln!(
                file,
                "| {arm} | {world} | {:.3} | {:.3} | {:.3} | {:.3} | {:.3} |",
                costs(0),
                costs(1),
                x("phase0_accepted"),
                x("phase1_accepted"),
                x("reserve48")
            )?;
        }
    }
    writeln!(
        file,
        "\n## Secondary conditional effects\n\nOpening continued permission after a common history, in points with pointwise 95% intervals. Each world has its own denominator. The eligible set is defined at contact.\n\n| Contrast | World | Set | Cases | Switching | Survival +48 | End survival |\n|---|---|---|---:|---:|---:|---:|"
    )?;
    for (initial, base, open) in [("E", "EE", "EU"), ("U", "UE", "UU")] {
        for (w, world) in worlds.iter().enumerate() {
            for set in ["contact", "eligible"] {
                let effect = |m: &str| get(initial, w, &format!("post_{m}_given_{set}"));
                let n = effect("switch").support;
                let metric = if set == "contact" {
                    "contact"
                } else {
                    "contact_eligible"
                };
                assert_eq!(n, get(base, w, metric).numerator);
                assert_eq!(n, get(open, w, metric).numerator);
                let [s, l, h] = ["switch", "survival48", "end_survival"].map(|m| {
                    let v = effect(m);
                    assert_eq!(v.support, n);
                    let endpoint = match m {
                        "switch" => "cp3_switch",
                        "survival48" => "cp3_alive",
                        _ => "end_survival",
                    };
                    assert_eq!(
                        v.numerator,
                        100 * (get(open, w, endpoint).numerator - get(base, w, endpoint).numerator)
                    );
                    format!("{:+.3} [{:+.3}, {:+.3}]", v.point, v.lo, v.hi)
                });
                writeln!(
                    file,
                    "| {open} − {base} | {world} | {set} | {n} | {s} | {l} | {h} |"
                )?;
            }
        }
    }
    let total = counts["all"];
    assert_eq!(total, assigned * 4);
    writeln!(
        file,
        "\n## Exact within-world checks\n\nEach row counts comparisons between two post-contact rules within the same initial rule and world. Categories overlap. Every case contributes 48 nominal positions, including positions after death.\n\n| Condition | Comparisons |\n|---|---:|"
    )?;
    for (label, field) in [
        ("Total", "all"),
        ("No contact through +48", "absent"),
        ("Contact at zero", "offset0"),
        ("Contact at 47", "offset47"),
        ("Fatal contact settlement", "fatal_contact"),
        ("Zero tokens after contact", "zero_tokens"),
        ("Last token spent at contact", "last_token"),
        ("Identical full physical trajectory", "full_identity"),
    ] {
        writeln!(file, "| {label} | {} |", counts.get(field).unwrap_or(&0))?;
    }
    file.flush()?;
    Ok(())
}
