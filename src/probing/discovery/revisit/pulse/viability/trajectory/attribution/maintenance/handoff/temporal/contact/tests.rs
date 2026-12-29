use super::*;
#[test]
fn first_is_physical_and_inclusive() {
    let w = World::new(block(51_000_000, 0), false, &mut io::sink()).unwrap();
    let start = (State::initial(&w, 0), Ledger::default());
    for t in [0, 8, 9, 36, 46, 47] {
        let mut z = Branch::new(&start);
        let feedback = Some((0, -12, false));
        z.record_contact(t, (0, 1), 1, feedback, 2, 1);
        z.record_contact(t, (1, 1), 1, None, 2, 1);
        assert_eq!(offset(z.first), -1);
        z.record_contact(t, (1, 0), 1, feedback, 2, 1);
        assert_eq!(offset(z.first), t as i32);
        for arm in 0..4 {
            for j in 0..=48 {
                let open = if j <= t {
                    arm == 1 || arm == 3
                } else {
                    arm >= 2
                };
                assert_eq!(
                    permitted(arm, z.first, j),
                    open || matches!(j, 0 | 9 | 18 | 27 | 36 | 48)
                );
            }
        }
    }
}
#[test]
fn bridge_order_and_terminal_cases() {
    let tmp = std::env::temp_dir().join(format!("contact-{}", std::process::id()));
    fs::create_dir(&tmp).unwrap();
    let mut q = std::array::from_fn(|_| Table::new(Input::Full));
    for table in &mut q {
        for row in &mut table.q {
            row[1] = 1.;
        }
    }
    for (i, b) in [1, 256].into_iter().enumerate() {
        let mut w =
            World::new(block(51_000_001 + i as u64, i * 2), false, &mut io::sink()).unwrap();
        w.boundary = b;
        let mut reference = Streams20::new(&tmp, 9).unwrap();
        let start = prefix20(&w, 2, i, &q, &mut reference.trace).unwrap();
        for arm in [0, 3] {
            follow(&w, 2, i, i, arm, arm, &q, &start, &mut reference).unwrap();
        }
        reference.flush().unwrap();
        for pass in 0..2 {
            w.sample = pass == 1;
            let trial = Trial {
                w: &w,
                k: 2,
                c: i,
                q: &q,
                tags: LABELS.map(str::to_owned),
            };
            let mut out = Output::open(&tmp, pass).unwrap();
            let order = if pass == 0 {
                [0, 1, 2, 3]
            } else {
                [3, 2, 1, 0]
            };
            quartet(&trial, &start, i, 0, &mut out, order).unwrap();
            for (j, energy) in [0, 2, 192].into_iter().enumerate() {
                let mut s = start.clone();
                s.0.tokens = 1;
                s.0.energy = energy;
                quartet(&trial, &s, i, 4 + j * 4, &mut out, order).unwrap();
            }
            out.finish().unwrap();
        }
        for name in ["life", "assays", "checks", "visits", "positions"] {
            assert_eq!(
                fs::read(tmp.join(format!("000-{name}.csv"))).unwrap(),
                fs::read(tmp.join(format!("001-{name}.csv"))).unwrap()
            );
        }
        let read = |p: &str| {
            fs::read_to_string(tmp.join(p))
                .unwrap()
                .lines()
                .skip(1)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        };
        let a = read("000-assays.csv");
        let life = read("000-life.csv");
        for r in read("009-assays.csv") {
            let mut f = r.split(',');
            let arm: usize = f.next().unwrap().parse().unwrap();
            let cp: usize = f.next().unwrap().parse().unwrap();
            assert_eq!(a[arm + 4 * cp], r);
        }
        for r in read("009-life.csv") {
            let old: Vec<_> = r.split(',').collect();
            let new: Vec<_> = life[old[0].parse::<usize>().unwrap()].split(',').collect();
            assert_eq!(&new[13..21], &old[13..21]);
        }
        for r in &read("000-checks.csv")[2..] {
            assert!(r.ends_with(",1"));
        }
    }
    fs::remove_dir_all(tmp).unwrap();
}
#[test]
fn namespaces() {
    let mut keys = std::collections::HashSet::new();
    for (base, count) in [
        (20_000_000, 128),
        (30_000_000, 1),
        (BASE, 128),
        (VALIDATION, 1),
    ] {
        for i in 0..count {
            assert!(keys.insert(base + 4_000_000 + i));
            for j in 0..256 {
                assert!(keys.insert(base + i * 256 + j));
            }
        }
    }
    for root in [
        31_000_000, 31_000_001, 31_000_010, 51_000_000, 51_000_001, 51_000_002,
    ] {
        assert!(keys.insert(root));
    }
}

#[test]
fn guard_rejects_divergence_after_last_token_or_final_position() {
    let w = World::new(block(51_000_000, 0), false, &mut io::sink()).unwrap();
    let start = (State::initial(&w, 0), Ledger::default());
    for (first, tokens) in [(None, 1), (Some(0), 0), (Some(15), 0), (Some(47), 1)] {
        let mut branch = Branch::new(&start);
        branch.first = first;
        branch.trigger[0] = 64;
        branch.trigger[1] = tokens;
        let group = std::array::from_fn(|_| branch.clone());
        check_guards(&group, [None, None]);
        for initial in 0..2 {
            let mut violation = [None; 2];
            violation[initial] = Some(23);
            assert!(std::panic::catch_unwind(|| check_guards(&group, violation)).is_err());
        }
    }
}

#[test]
fn terminal_positions_preserve_the_original_clock() {
    let w = World::new(block(51_000_001, 2), false, &mut io::sink()).unwrap();
    let mut s = State::initial(&w, 0);
    s.energy = 0;
    let start = (s, Ledger::default());
    let q = std::array::from_fn(|_| Table::new(Input::Full));
    let trial = Trial {
        w: &w,
        k: 0,
        c: 0,
        q: &q,
        tags: LABELS.map(str::to_owned),
    };
    let tmp = std::env::temp_dir().join(format!("terminal-positions-{}", std::process::id()));
    fs::create_dir(&tmp).unwrap();
    let mut trace = writer(&tmp, 0, "trace", "unused").unwrap();
    for first in [None, Some(0), Some(8), Some(47)] {
        for arm in 0..4 {
            let mut b = Branch::new(&start);
            b.first = first;
            for off in 0..48 {
                assert!(
                    trial
                        .advance(&mut b, arm, off, &mut trace)
                        .unwrap()
                        .is_none()
                );
                let unrestricted = if first.is_some_and(|t| off > t) {
                    arm >= 2
                } else {
                    arm % 2 == 1
                };
                let slot = matches!(off, 0 | 9 | 18 | 27 | 36);
                assert_eq!(b.events[off], if slot || unrestricted { 2 } else { 0 });
            }
            assert_eq!(b.state.bouts, 0);
        }
    }
    drop(trace);
    fs::remove_dir_all(tmp).unwrap();
}
