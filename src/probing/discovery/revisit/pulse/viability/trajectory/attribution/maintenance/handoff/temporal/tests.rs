use super::*;

#[test]
fn masks_and_expiry() {
    let mut gaps = Vec::new();
    for (arm, slots) in OFFERS.iter().enumerate() {
        assert_eq!(
            (slots[0], slots[4], slots.iter().sum::<usize>()),
            (0, 36, 90)
        );
        let mut g: Vec<_> = slots.windows(2).map(|p| p[1] - p[0]).collect();
        assert_eq!(g.iter().sum::<usize>(), 36);
        g.sort_unstable();
        gaps.push(g);
        assert_eq!(
            (0..48).filter(|&i| offered(arm, i)).collect::<Vec<_>>(),
            slots
        );
        assert!(offered(arm, 48));
    }
    assert_eq!(gaps[1], gaps[2]);
    assert_eq!(gaps[0], [9; 4]);
    assert_eq!(gaps[1], [6, 6, 12, 12]);
    let mut h = Mind::default();
    for rank in 1..=13 {
        push(&mut h.errors, -2, rank == 1, 0);
        h.errors.recent[(rank - 1) % 12] += if rank == 1 { RECENT as f64 } else { 0. };
        assert_eq!(exposure(View::Physical, &h, 1) >= 8, rank <= 11);
        assert_eq!(
            (0..rank.min(12)).any(|i| recent(&h.errors, i) / RECENT == 1),
            rank <= 12
        );
        assert_eq!(Kind::Actual.read(&h.errors, 0, 0, 0).1 == 0, rank < 12);
    }
    for n in [7, 8] {
        h.visits[1] = n;
        assert_eq!(exposure(View::Lifetime, &h, 1) >= 8, n == 8);
    }
}
#[test]
fn unrestricted_bridge_and_read_only_observers() {
    let tmp = std::env::temp_dir().join(format!("temporal-bridge-{}", std::process::id()));
    fs::create_dir(&tmp).unwrap();
    let mut q = std::array::from_fn(|_| Table::new(Input::Full));
    for (x, tab) in q.iter_mut().enumerate() {
        for row in 0..STATES {
            tab.q[row][1] = f64::from(((row / 3 + x) % 2) as u8);
        }
    }
    for (i, boundary) in [1, 256].into_iter().enumerate() {
        let mut w = World::new(block(31_000_000 + i as u64, i), false, &mut io::sink()).unwrap();
        w.boundary = boundary;
        let mut original = Logs::open(&tmp, 10 + i).unwrap();
        let mut test = Streams20::new(&tmp, i).unwrap();
        for k in [0, 3] {
            for x in 0..2 {
                let p = prefix20(&w, k, x, &q, &mut test.trace).unwrap();
                let other = prefix(&w, k, x, &q, &mut original).unwrap();
                equal_minds(&p.0.mind, &other.mind);
                assert_eq!(
                    (p.0.bouts, p.0.energy, p.0.tokens),
                    (other.bouts, other.energy, other.tokens)
                );
                for c in 0..2 {
                    for world in [k, k + 4] {
                        let id = k * 8 + x * 4 + c * 2 + world / 4;
                        continuation18(
                            &w,
                            world,
                            x,
                            usize::from(x != c),
                            &other,
                            &q,
                            &mut original,
                            false,
                        )
                        .unwrap();
                        follow(&w, world, x, c, 3, id, &q, &p, &mut test).unwrap();
                    }
                }
            }
        }
        original.flush().unwrap();
        test.flush().unwrap();
        let read = |panel, name| -> Vec<Vec<i32>> {
            fs::read_to_string(tmp.join(format!("{panel:03}-{name}.csv")))
                .unwrap()
                .lines()
                .skip(1)
                .map(|line| line.split(',').map(|f| f.parse().unwrap()).collect())
                .collect()
        };
        let a = read(i, "assays");
        let old = read(10 + i, "assays");
        for (new, reference) in a.chunks_exact(6).zip(old.chunks_exact(5)) {
            for (j, r) in [0, 1, 3, 4, 5].into_iter().zip(reference) {
                assert_eq!((new[j][2], new[j][3]), (r[5], r[7]));
            }
        }
        for (l, r) in read(i, "life").iter().zip(read(10 + i, "lives")) {
            assert_eq!((l[13], l[14], l[16]), (r[9], r[10], r[11]));
        }

        // Physical trajectory and all non-trace products must survive a trace toggle.
        let p = prefix20(&w, 3, 1, &q, &mut test.trace).unwrap();
        for sample in [false, true] {
            w.sample = sample;
            let mut streams = Streams20::new(&tmp, 20 + usize::from(sample)).unwrap();
            for arm in 0..4 {
                follow(&w, 3, 1, 0, arm, arm, &q, &p, &mut streams).unwrap();
            }
            streams.flush().unwrap();
        }
        for name in ["life", "offers", "visits", "assays"] {
            assert_eq!(
                fs::read(tmp.join(format!("020-{name}.csv"))).unwrap(),
                fs::read(tmp.join(format!("021-{name}.csv"))).unwrap()
            );
        }
    }
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn denied_requests_and_fatal_attempts_keep_physical_accounting() {
    let w = World::new(block(31_000_010, 2), false, &mut io::sink()).unwrap();
    let mut q = std::array::from_fn(|_| Table::new(Input::Full));
    let mut saw_fatal_settlement = false;
    for k in [0, 1] {
        let initial = State::initial(&w, k);
        let p = initial.mind.evidence.choose(w.draws[0].scene.ties);
        assert_eq!(
            lookup(&initial, p, price(k), reader(0, 0, 0), &q, None).action,
            0
        );
        for row in &mut q[0].q {
            row[1] = 1.;
        }
        let mut denied = initial.clone();
        let mut ordinary = initial.clone();
        let request = lookup(&denied, p, price(k), reader(0, 0, 0), &q, None).action;
        assert_eq!(request, 1);
        let result = denied.step(&w, k, p, request * usize::from(offered(0, 1)));
        assert_eq!(result, ordinary.step(&w, k, p, 0));
        assert_eq!(result.0, p);
        equal_minds(&denied.mind, &ordinary.mind);
        assert_eq!(denied.tokens, 64);
        let mut fatal = initial.clone();
        fatal.energy = 2;
        let (a, obs) = fatal.step(&w, k, p, request);
        let mut cost = Ledger::default();
        cost.advance(&fatal, 2, price(k), a, obs);
        assert_eq!(
            (fatal.death, fatal.bouts, fatal.tokens, obs, cost.fee),
            (1, 1, 63, None, 0)
        );
        assert_eq!(cost.fatal_shortfall, price(k));
        let mut empty = initial.clone();
        empty.tokens = 0;
        assert_eq!(
            lookup(&empty, p, price(k), reader(0, 0, 0), &q, None).action,
            0
        );
        for t in 1..128 {
            let mut s = initial.clone();
            s.energy = 4;
            s.bouts = t - 1;
            for m in 0..2 {
                let mut trial = s.clone();
                let (a, obs) = trial.step(&w, k, (m, w.draws[t - 1].cmd[m]), 0);
                if trial.death == 2 {
                    let mut log = Ledger::default();
                    log.advance(&trial, 4, 0, a, obs);
                    assert_eq!((log.feedback, log.base, log.settle), (1, 2, -2));
                    saw_fatal_settlement = true;
                }
            }
        }
        for row in &mut q[0].q {
            row[1] = 0.;
        }
    }
    assert!(saw_fatal_settlement);
}
