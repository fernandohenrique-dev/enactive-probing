//! Verify each assigned life from restored inputs and retain the full sequence
//! of completed new-marker observations as a compact post-boundary bitset.
use super::*;
use std::io::{BufRead, BufReader};
fn records(
    raw: &Path,
    i: usize,
    name: &str,
) -> io::Result<impl Iterator<Item = io::Result<String>>> {
    Ok(
        BufReader::new(File::open(raw.join(format!("{i:03}-{name}.csv")))?)
            .lines()
            .skip(1),
    )
}
fn values(rows: &mut impl Iterator<Item = io::Result<String>>) -> io::Result<Vec<i32>> {
    rows.next()
        .ok_or_else(|| io::Error::other("short archive"))??
        .split(',')
        .map(|s| s.parse().map_err(io::Error::other))
        .collect()
}
fn panel_gaps(tables: &Path, raw: &Path, dest: &Path, i: usize) -> io::Result<()> {
    let q = replay::tables(tables, i)?;
    let mut lives = records(raw, i, "life")?;
    let mut visits = records(raw, i, "visits")?;
    let mut f = writer(dest, i, "new-feedback", "id,completed_mask_hex")?;
    let mut id = 0;
    for (j, cell) in schedule(i, 24_000_000, 4).into_iter().enumerate() {
        let w = World::new(
            block(PROSPECTIVE + (i * 256 + j) as u64, cell),
            false,
            &mut io::sink(),
        )?;
        for resource in 0..4 {
            for history in 0..2 {
                let mut initial = State::initial(&w, resource);
                while initial.energy > 0 && initial.bouts + 1 < w.boundary {
                    let p = initial
                        .mind
                        .evidence
                        .choose(w.draws[initial.bouts].scene.ties);
                    let r = lookup(
                        &initial,
                        p,
                        price(resource),
                        reader(history, 0, 0),
                        &q,
                        None,
                    );
                    initial.step(&w, resource, p, r.action);
                }
                for incoming in 0..2 {
                    for mask in 0..4 {
                        for world in 0..2 {
                            let k = resource + world * 4;
                            let l = values(&mut lives)?;
                            let v = values(&mut visits)?;
                            assert_eq!((l[0], v[0], l[1]), (id, id, w.b.root as i32));
                            let mut state = initial.clone();
                            let mut bits = [0u64; 64];
                            let mut count = [0; 2];
                            let (mut first, mut last, mut lo, mut hi) = (0, 0, i32::MAX, 0);
                            while state.energy > 0 && state.bouts < H {
                                let off = state.bouts + 1 - w.boundary;
                                let p = state.mind.evidence.choose(w.draws[state.bouts].scene.ties);
                                let allowed = off >= 48
                                    || match mask {
                                        0 => matches!(off, 0 | 9 | 18 | 27 | 36),
                                        1 => matches!(off, 0 | 6 | 18 | 30 | 36),
                                        2 => matches!(off, 0 | 12 | 18 | 24 | 36),
                                        _ => true,
                                    };
                                let redirect = if allowed {
                                    lookup(&state, p, price(k), reader(incoming, 0, 0), &q, None)
                                        .action
                                } else {
                                    0
                                };
                                let (a, o) = state.step(&w, k, p, redirect);
                                if a.0 == w.b.new_marker() && o.is_some() {
                                    bits[off / 64] |= 1u64 << (off % 64);
                                    count[redirect] += 1;
                                    let t = state.bouts as i32;
                                    if first == 0 {
                                        first = t;
                                    } else {
                                        lo = lo.min(t - last);
                                        hi = hi.max(t - last);
                                    }
                                    last = t;
                                }
                            }
                            assert_eq!(
                                [
                                    state.bouts as i32,
                                    state.energy,
                                    state.tokens as i32,
                                    state.death as i32
                                ],
                                l[13..17]
                            );
                            assert_eq!([first, last, count[0], count[1]], v[1..5]);
                            assert_eq!([if lo == i32::MAX { 0 } else { lo }, hi], v[7..9]);
                            assert_eq!(
                                (bits[0] & ((1u64 << 48) - 1)).count_ones() as i32,
                                v[9] + v[10]
                            );
                            write!(f, "{id},")?;
                            if let Some(end) = bits.iter().rposition(|&x| x != 0) {
                                for limb in &bits[..=end] {
                                    write!(f, "{limb:016x}")?;
                                }
                            }
                            writeln!(f)?;
                            id += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(id, 32768);
    assert!(lives.next().is_none() && visits.next().is_none());
    f.flush()
}
pub fn run(tables: &Path, raw: &Path, dest: &Path) -> io::Result<()> {
    fs::create_dir(dest)?;
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..6)
            .map(|lane| {
                scope.spawn(move || -> io::Result<()> {
                    for i in (lane..128).step_by(6) {
                        panel_gaps(tables, raw, dest, i)?;
                        eprintln!("matched full lives and visits for panel {i}");
                    }
                    Ok(())
                })
            })
            .collect();
        for w in workers {
            w.join().unwrap()?;
        }
        Ok(())
    })
}
