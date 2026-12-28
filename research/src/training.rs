//! Cross-check practice assignments and frozen-table update totals independently.
use super::*;
use late::{base, files};
use std::collections::HashMap;
pub fn audit(stage: usize, data: &Path, cells: &[Option<(usize, usize, usize)>]) -> Result {
    let policies = match stage {
        14 => "L E P",
        15 => "T B L N",
        16 => "A P C T N",
        17 => "H A D",
        _ => unreachable!(),
    };
    let policies: Vec<_> = policies.split_whitespace().collect();
    let mut roots = vec![None; 32768];
    let mut balance = vec![[0; 32]; 128];
    let mut expected = HashMap::<(usize, String, usize), [usize; 2]>::new();
    let mut seen = vec![false; 32768 * policies.len()];
    for path in files(data, stage, "training") {
        rows(path, |_, r| {
            let i = n(r[0]) - (base(stage) - 40000);
            let j = policies.iter().position(|x| *x == r[5]).unwrap();
            assert!(!std::mem::replace(&mut seen[policies.len() * i + j], true));
            let assignment = [1, 2, 3, 4].map(|k| n(r[k]));
            assert_eq!(*roots[i].get_or_insert(assignment), assignment);
            if j == 0 {
                balance[i / 256][(2 * assignment[0] + assignment[1]) * 8 + assignment[2]] += 1;
            }
            for epoch in [64, 256] {
                if i % 256 < epoch {
                    let v = expected.entry((i / 256, r[5].into(), epoch)).or_default();
                    v[0] += n(r[6]) - n(r[8]);
                    v[1] += n(r[8]);
                }
            }
        })?;
    }
    assert!(seen.iter().all(|x| *x));
    assert!(balance.iter().all(|v| *v == [8; 32]));
    let mut totals = HashMap::new();
    for path in files(data, stage, "tables") {
        rows(path, |_, r| {
            let s = n(r[3]);
            let epoch = n(r[2]);
            assert!(s < 144 && matches!(epoch, 0 | 64 | 256));
            let (flags, count) = totals
                .entry((n(r[0]), r[1].to_string(), epoch))
                .or_insert(([false; 144], [0usize; 2]));
            assert!(!std::mem::replace(&mut flags[s], true));
            for a in 0..2 {
                let q = r[4 + a].parse::<f64>().unwrap();
                let updates = n(r[6 + a]);
                assert!(q.is_finite() && (updates > 0 || q == 0.));
                if epoch == 0 || a == 1 && s.is_multiple_of(3) {
                    assert_eq!(updates, 0);
                }
                count[a] += updates;
            }
        })?;
    }
    let extra = match stage {
        16 => 2,
        17 => 1,
        _ => 0,
    };
    assert_eq!(totals.len(), 128 * (3 * policies.len() + extra));
    for (key, (states, count)) in totals {
        assert!(states.iter().all(|x| *x));
        if key.2 > 0 && policies.contains(&key.1.as_str()) {
            assert_eq!(count, expected.remove(&key).unwrap());
        }
    }
    assert!(expected.is_empty());
    if stage == 14 {
        let matches = (0..127)
            .filter(|&i| {
                (0..256).all(|j| {
                    let (old, pol, _) = cells[i * 256 + j].unwrap();
                    2 * old + pol == roots[(i + 1) * 256 + j].unwrap()[2] % 4
                })
            })
            .count();
        let late = cells.iter().flatten().filter(|(_, _, b)| *b > 32).count();
        println!(
            "Adjacent assignment matches {matches}/127. Decision 33 preceded changed feedback on {late} roots."
        );
    }
    println!("Stage {stage} verified all practice assignments and training update counts.");
    Ok(())
}
