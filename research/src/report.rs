//! A compact reviewer-facing report generated from unrounded Rust estimates.
use super::*;
use std::collections::BTreeMap;
use std::fmt::Write as _;
pub fn render(dir: &Path, stage: usize) -> Result<String> {
    let mut values = BTreeMap::new();
    let mut order = Vec::new();
    rows(dir.join("intervals.csv"), |_, r| {
        order.push(r[0].to_owned());
        let v = [1, 2, 3].map(|i| r[i].parse::<f64>().unwrap());
        assert!(values.insert(r[0].to_owned(), v).is_none());
    })?;
    let mut text = format!(
        "# Stage {stage} · Paired study report\n\nAll 32,768 held-out roots remain assigned across 128 panels. Intervals use 10,000 paired panel draws and linear percentiles.\n"
    );
    if stage == 17 {
        let primary = values["recognition48 H-A"];
        writeln!(
            text,
            "\n**H minus A at +48 was {:+.3} [{:+.3}, {:+.3}] points.** The primary target requires a lower limit above +1. A failed target leaves subsequent checks exploratory.\n",
            primary[0], primary[1], primary[2]
        )?;
        text.push_str("## Ordered checks\n\n| Order | Measure | Estimate [95% interval] | Rule | Outcome |\n| --- | --- | --- | --- | --- |\n");
        for (rank, key, rule, threshold) in [
            ("1", "recognition48 H-A", ">", 1.),
            ("1", "positive48 H-A", ">", 0.),
            ("1", "switch48.1 H-A", "<", 1.),
            ("2", "v H-A", ">", -2.),
            ("2", "v0 H-A", ">", -2.),
            ("2", "v1 H-A", ">", -2.),
            ("2", "end H-A", ">", -2.),
            ("2", "token48.0 H-A", ">", -2.),
            ("2", "token48.1 H-A", ">", -2.),
            ("3", "readiness H-A", ">", 5.),
            ("3", "readiness H-H1", ">", 0.),
            ("3", "readiness difference block3", ">", 0.),
            ("3", "supported bit 256", ">", 5.),
            ("3", "bit 0", "=", 0.),
            ("4", "HA-AA", ">", 0.),
            ("4", "intact-minus", ">", 0.),
            ("4 optional", "older-minus", ">", 0.),
            ("5", "recognition48 H-D", ">", 0.),
            ("5", "recognition48 H-K", ">", 0.),
            ("5", "recognition48 H-Y", ">", 0.),
            ("5", "v H-G", ">", -2.),
            ("5", "v H-R", ">", -2.),
            ("6", "direction0", ">", 0.),
            ("6", "direction1", ">", 0.),
            ("6", "direction difference", "inside ±", 5.),
            ("6", "retained H-A", ">", -2.),
        ] {
            let [x, l, h] = values[key];
            let (pass, miss) = match rule {
                ">" => (l > threshold, h <= threshold),
                "<" => (h < threshold, l >= threshold),
                "=" => (
                    l == threshold && h == threshold,
                    l != threshold || h != threshold,
                ),
                _ => (
                    l > -threshold && h < threshold,
                    h <= -threshold || l >= threshold,
                ),
            };
            let result = if pass {
                "Pass"
            } else if miss {
                "Miss"
            } else {
                "Inconclusive"
            };
            writeln!(
                text,
                "| {rank} | {key} | {x:+.3} [{l:+.3}, {h:+.3}] | {rule} {threshold} | {result} |"
            )?;
        }
        let labels = [
            "bit 256 supported0",
            "bit 256 supported1",
            "omission eligible",
            "distinct",
        ];
        let mut panels = [0; 4];
        rows(dir.join("panels.csv"), |_, r| {
            if let Some(i) = labels.iter().position(|&s| s == r[0]) {
                panels[i] += usize::from(r[2].parse::<f64>().unwrap() > 0.);
            }
        })?;
        text.push_str("\n### Support\n\n| Measure | Assigned share | Panels | Outcome |\n| --- | --- | --- | --- |\n");
        for (key, p) in labels.into_iter().zip(panels) {
            let v = values[key][0];
            writeln!(
                text,
                "| {key} | {v:.3}% | {p} | {} |",
                if p >= 64 && v >= 1. {
                    "Pass"
                } else {
                    "Insufficient"
                }
            )?;
        }
        text.push_str("\n### Exploratory handoffs\n\nThe first letter identifies the history and the second identifies the continuation. Both use the same assigned denominator.\n\n| Sequence | Net recognition at +48 |\n| --- | --- |\n");
        for tag in ["AA", "AH", "HH", "HA"] {
            let [x, l, h] = values[&format!("copy {tag}")];
            writeln!(text, "| {tag} | {x:.3} [{l:.3}, {h:.3}] |")?;
        }
    }
    text.push_str("\n## All paired estimates\n\n| Measure | Estimate | Lower | Upper |\n| --- | ---: | ---: | ---: |\n");
    for key in order {
        let [x, l, h] = values[&key];
        writeln!(text, "| {key} | {x:.6} | {l:.6} | {h:.6} |")?;
    }
    Ok(text)
}
