//! Restore frozen tables and compare all +48 trajectories against collected assay records.
use super::*;
use std::io::{BufRead, BufReader};
fn lines(raw: &Path, i: usize, name: &str) -> io::Result<impl Iterator<Item = io::Result<String>>> {
    Ok(
        BufReader::new(File::open(raw.join(format!("{i:03}-{name}.csv")))?)
            .lines()
            .skip(1),
    )
}
pub(super) fn tables(raw: &Path, i: usize) -> io::Result<Models18> {
    let mut q: Models18 = std::array::from_fn(|_| Table::new(Input::Full));
    let mut seen = [[false; STATES]; 4];
    for line in lines(raw, i, "tables")? {
        let line = line?;
        let f: Vec<_> = line.split(',').collect();
        let x = ["A", "H", "Ap", "Hp"]
            .iter()
            .position(|s| *s == f[1])
            .unwrap();
        let s: usize = f[3].parse().unwrap();
        assert!(!seen[x][s]);
        seen[x][s] = true;
        q[x].q[s] = [4, 5].map(|j| f[j].parse().unwrap());
        q[x].n[s] = [6, 7].map(|j| f[j].parse().unwrap());
    }
    assert!(seen.iter().flatten().all(|v| *v));
    Ok(q)
}
fn panel(raw: &Path, dest: &Path, i: usize) -> io::Result<()> {
    let q = tables(raw, i)?;
    let mut assays = lines(raw, i, "assays")?;
    let mut visits = writer(
        dest,
        i,
        "visits",
        "root,context,prefix,arm,new_ordinary,new_redirected,ordinary_observations,redirect_observations,correct_redirects,alive48,preference_changed_without_new_visit",
    )?;
    for (j, c) in schedule(i, 2200000, 4).into_iter().enumerate() {
        let w = World::new(
            block(640000 + (i * 256 + j) as u64, c),
            false,
            &mut io::sink(),
        )?;
        for k in 0..4 {
            let mut prefixes = [State::initial(&w, k), State::initial(&w, k)];
            for (x, s) in prefixes.iter_mut().enumerate() {
                for t in 1..w.boundary {
                    if s.energy == 0 {
                        break;
                    }
                    let p = s.mind.evidence.choose(w.draws[t - 1].scene.ties);
                    let a = lookup(s, p, price(k), reader(x, 0, 0), &q, None).action;
                    s.step(&w, k, p, a);
                }
            }
            for (x, own) in prefixes.iter().enumerate() {
                for arm in 0..10 {
                    for context in [k, k + 4] {
                        let mut s = own.clone();
                        if matches!(arm, 6 | 7) && s.energy > 0 && prefixes[1 - x].energy > 0 {
                            s.energy = s.energy.min(prefixes[1 - x].energy);
                            s.tokens = s.tokens.min(prefixes[1 - x].tokens);
                        }
                        let mut first = 0;
                        let mut obs = [0; 2];
                        let mut new = [0; 2];
                        let mut correct = [0; 2];
                        let mut redirects = 0;
                        let mut charge = 0;
                        let mut initial = -1;
                        for offset in 0..=48 {
                            let t = w.boundary + offset;
                            if [0, 12, 48].contains(&offset) {
                                let line = assays.next().unwrap()?;
                                let r: Vec<i64> =
                                    line.split(',').map(|s| s.parse().unwrap()).collect();
                                let score = if s.energy > 0 {
                                    choice(&w, &s.mind)
                                } else {
                                    -1
                                };
                                if offset == 0 {
                                    initial = score;
                                }
                                assert_eq!(
                                    r,
                                    [
                                        w.b.root as i64,
                                        context as i64,
                                        x as i64,
                                        arm as i64,
                                        t as i64,
                                        i64::from(score),
                                        first,
                                        i64::from(s.energy),
                                        redirects,
                                        obs.iter().sum(),
                                        correct.iter().sum(),
                                        charge
                                    ]
                                );
                                if offset == 48 {
                                    let changed = initial >= 0
                                        && score >= 0
                                        && initial.cmp(&16) != score.cmp(&16)
                                        && first == 0;
                                    writeln!(
                                        visits,
                                        "{},{context},{x},{arm},{},{},{},{},{},{},{}",
                                        w.b.root,
                                        new[0],
                                        new[1],
                                        obs[0],
                                        obs[1],
                                        correct[1],
                                        usize::from(s.energy > 0),
                                        usize::from(changed)
                                    )?;
                                    break;
                                }
                            }
                            if s.energy > 0 {
                                let p = s.mind.evidence.choose(w.draws[t - 1].scene.ties);
                                let a = lookup(&s, p, price(k), reader(x, arm, offset), &q, None)
                                    .action;
                                charge += i64::from(s.energy.min(2 + price(k) * a as i32));
                                redirects += a as i64;
                                let (site, outcome) = s.step(&w, context, p, a);
                                if let Some((_, pay, stay)) = outcome {
                                    obs[a] += 1;
                                    correct[a] += i64::from((pay > 0) == stay);
                                    if site.0 == w.b.new_marker() {
                                        new[a] += 1;
                                        if first == 0 {
                                            first = t as i64;
                                        }
                                    }
                                }
                            }
                        }
                        if arm < 4 {
                            for _ in 0..2 {
                                assays.next().unwrap()?;
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(assays.next().is_none());
    visits.flush()
}
pub fn run(raw: &Path, dest: &Path) -> io::Result<()> {
    fs::create_dir(dest)?;
    std::thread::scope(|scope| {
        let threads: Vec<_> = (0..6)
            .map(|offset| {
                scope.spawn(move || -> io::Result<()> {
                    for i in (offset..128).step_by(6) {
                        panel(raw, dest, i)?;
                        eprintln!("Verified panel {i}");
                    }
                    Ok(())
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap()?;
        }
        Ok(())
    })
}
