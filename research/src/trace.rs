//! Independent online reconstruction. No calls to simulator code.
use super::*;
use late::{arms, base, files};
use std::collections::{HashMap, HashSet, VecDeque};
type Evidence = [usize; 16];
type Key = (usize, usize, String);
fn phase(s: &str) -> usize {
    match s {
        "acquisition" => 0,
        "true-reversal" => 1,
        "sham" => 2,
        _ => panic!("bad phase {s}"),
    }
}
fn time(b: usize, t: usize) -> usize {
    if b == 0 {
        0
    } else {
        [0, 64, 128, 256, 512, 1024, 2048, 4096]
            .iter()
            .position(|&v| v == t)
            .unwrap()
            + 7 * (b - 1)
    }
}
fn decode(r: &[&str], j: usize) -> usize {
    if r[j].is_empty() { 0 } else { n(r[j]) }
}
fn online(stage: usize, data: &Path, prefix: &str) -> Result<[u8; 32]> {
    let mut reference = HashMap::new();
    let mut observed = HashMap::new();
    let mut errors: [VecDeque<f64>; 2] = Default::default();
    let mut initial_errors = errors.clone();
    let mut history = [[0; 16]; 3];
    let mut initial = history;
    let mut worlds = HashMap::new();
    let mut roots = HashSet::new();
    let (mut first, mut next, mut count, mut pending) = (0, 1, 0, false);
    let mut segment = [0usize; 16];
    let mut events = Vec::new();
    let mut schedules = HashMap::new();
    let mut digest = Sha256::new();
    let file = if stage < 12 {
        "trace.csv.gz".into()
    } else {
        format!("{prefix}online.csv.gz")
    };
    let offset = match stage {
        10 => 0,
        11 => 6,
        _ => 4,
    };
    let size = rows(data.join(file), |_, row| {
        let r = &row[offset..];
        let root = n(r[0]);
        let old = n(r[1]);
        let b = phase(r[4]);
        let t = n(r[5]);
        if t == 1 {
            next = 1;
            count = 0;
            first = 0;
            events.clear();
            segment = [0; 16];
            if b == 0 {
                worlds.clear();
                assert!(roots.insert(root));
                history = [[0; 16]; 3];
                errors = Default::default();
            } else {
                history = initial;
                errors = initial_errors.clone();
            }
        }
        assert_eq!(next, t);
        next += 1;
        let m = n(r[8]);
        let c = n(r[10]);
        let p = n(r[12]);
        let side = m ^ n(r[6]);
        let j = 19 + 3 * side;
        let food = n(r[j]);
        let control = old ^ usize::from(b == 1);
        assert_eq!(n(r[2]), old ^ 1);
        assert_eq!(n(r[7]), control);
        assert_eq!(n(r[9]), 16 + side * 8);
        assert_eq!(
            p,
            food ^ (if m == control { c } else { n(r[j + 1]) }) ^ n(r[3]) ^ n(r[j + 2])
        );
        assert_eq!(int(r[13]), food as i32 * 24 - 12);
        assert_eq!(int(r[15]), int(r[14]) * int(r[13]) - 2);
        assert_eq!(&r[16..19], ["2", "6", "8"]);
        if b > 0 {
            let signature = [6, 11, 19, 20, 21, 22, 23, 24].map(|j| n(r[j]));
            assert_eq!(*worlds.entry(t).or_insert(signature), signature);
        }
        let index = 8 * m + 4 * c + 2 * p;
        let [bad, good] = [history[0][index], history[0][index + 1]];
        let prediction = (good + 1) as f64 / (good + bad + 2) as f64;
        assert_eq!(n(r[14]), usize::from(good > bad));
        if stage >= 11 {
            let shift = usize::from(stage == 11);
            let pm = n(row[shift]);
            let pc = n(row[shift + 1]);
            let trigger = row[shift + 2];
            assert!((row[offset - 1].parse::<f64>().unwrap() - prediction).abs() < 1e-12);
            if stage == 11 {
                let score = if errors[pm].len() == 16 {
                    errors[pm].iter().sum::<f64>() / 16.
                } else {
                    -1.
                };
                assert!((score - row[4].parse::<f64>().unwrap()).abs() < 1e-12);
                if row[0] == "surprise" {
                    if t % 64 == 1 {
                        pending = true;
                    }
                    if pending && (score >= 0.2 || t.is_multiple_of(64)) {
                        assert_eq!(trigger, if score >= 0.2 { "Alarm" } else { "Deadline" });
                        pending = false;
                    } else {
                        assert_eq!(trigger, "Ordinary");
                    }
                }
            }
            if trigger == "Ordinary" {
                assert_eq!((pm, pc), (m, c));
            } else {
                assert_eq!((t - 1) / 64, count);
                count += 1;
                if stage == 11 {
                    assert_ne!(m, pm);
                    events.push(format!("{t}:{trigger}:{m}:{c}"));
                } else {
                    assert_eq!(trigger, "Random");
                    let freq = [0, 1].map(|d| {
                        history[0][8 * m + 4 * d..8 * m + 4 * d + 4]
                            .iter()
                            .sum::<usize>()
                    });
                    events.push(format!("{t}.{pm}{pc}.{m}{c}.{}.{}", freq[0], freq[1]));
                }
            }
            if errors[m].len() == 16 {
                errors[m].pop_front();
            }
            errors[m].push_back((food as f64 - prediction).powi(2));
        }
        for (a, command) in [c, n(r[11]), 0].into_iter().enumerate() {
            history[a][8 * m + 4 * command + 2 * p + food] += 1;
        }
        segment[index + food] += 1;
        if first == 0 && m != old {
            first = t;
        }
        if b == 0 && t == 512 {
            initial = history;
            initial_errors = errors.clone();
        }
        if (b == 0 && t == 512) || (b > 0 && t >= 64 && t.is_power_of_two()) {
            let k = time(b, t);
            if stage == 10 {
                assert!(reference.insert((root, k), (segment, first)).is_none());
                segment = [0; 16];
            }
            if stage >= 12 {
                assert!(observed.insert((root, k), history).is_none());
                if b > 0 {
                    assert_eq!(count, t / 64);
                }
            }
        }
        if t == 4096 && stage >= 11 {
            let policy = if stage == 11 { row[0] } else { prefix };
            assert!(
                schedules
                    .insert((root, b, policy.to_owned()), events.clone())
                    .is_none()
            );
        }
    })?;
    assert_eq!(roots.len(), 64);
    assert_eq!(size, 64 * (512 + if stage == 11 { 6 } else { 2 } * 4096));
    if stage == 10 {
        rows(data.join("diagnostics.csv.gz"), |_, r| {
            let root = n(r[0]);
            if !roots.contains(&root) {
                return;
            }
            let k = time(phase(r[4]), n(r[5]));
            let (counts, first) = reference.remove(&(root, k)).unwrap();
            assert_eq!(first, decode(r, 6));
            assert_eq!(counts, std::array::from_fn(|j| n(r[7 + j])));
        })?;
        assert!(reference.is_empty());
    }
    if stage == 11 {
        rows(data.join("blocks.csv.gz"), |_, r| {
            let root = n(r[0]);
            if !roots.contains(&root) {
                return;
            }
            let v = schedules
                .remove(&(root, phase(r[4]), r[3].to_owned()))
                .unwrap();
            assert_eq!(
                v,
                r[134]
                    .split('|')
                    .filter(|s| !s.is_empty())
                    .map(|s| s.rsplit_once(':').unwrap().0)
                    .collect::<Vec<_>>()
            );
        })?;
        assert!(schedules.is_empty());
    }
    if stage == 13 {
        rows(data.join("slots.csv.gz"), |_, r| {
            let root = n(r[1]);
            if !roots.contains(&root) || !prefix.starts_with(r[0]) {
                return;
            }
            let v = schedules
                .remove(&(root, n(r[2]), prefix.to_owned()))
                .unwrap();
            assert_eq!(v, r[14].split_whitespace().collect::<Vec<_>>());
        })?;
        assert!(schedules.is_empty());
    }
    if stage >= 12 {
        let mut assays = HashMap::new();
        assert_eq!(observed.len(), 64 * 15);
        rows(data.join(format!("{prefix}scores.csv.gz")), |_, r| {
            let root = n(r[0]);
            if !roots.contains(&root) {
                return;
            }
            let k = time(n(r[3]), n(r[4]));
            let m = n(r[5]);
            let h = observed[&(root, k)];
            let counts: [[usize; 8]; 5] =
                std::array::from_fn(|a| std::array::from_fn(|j| n(r[7 + 13 * a + j])));
            for (a, b) in [0, 2, 3].into_iter().enumerate() {
                assert_eq!(h[a][m * 8..m * 8 + 8], counts[b]);
            }
            let scores: [[i32; 4]; 9] =
                std::array::from_fn(|a| std::array::from_fn(|j| int(r[72 + 7 * a + j])));
            assert!(
                assays
                    .insert((root, k, m), (counts, scores, 0u64))
                    .is_none()
            );
        })?;
        let records = rows(data.join(format!("{prefix}matched.csv.gz")), |_, r| {
            digest.update(r[..13].join(",").as_bytes());
            let branch = phase(r[3]);
            let k = time(branch, n(r[4]));
            let m = n(r[5]);
            let site = m ^ n(r[1]);
            let scene = n(r[6]);
            let c = n(r[9]);
            let p = n(r[10]);
            let food = n(r[8]);
            let side = site ^ ((scene >> 2) & 1);
            assert_eq!(n(r[7]), [4, 11, 20, 29][scene % 4] + 8 * side);
            assert_eq!(food, (scene >> (3 + side)) & 1);
            assert_eq!(
                p,
                food ^ (if site == usize::from(branch == 1) {
                    c
                } else {
                    n(r[12])
                }) ^ n(r[11])
                    ^ n(r[2])
            );
            let (counts, scores, mask) = assays.get_mut(&(n(r[0]), k, m)).unwrap();
            let flag = 1u64 << (scene * 2 + c);
            assert_eq!(*mask & flag, 0);
            *mask |= flag;
            for (j, a) in [0, 0, 1, 1, 2, 2, 3, 4, 4].into_iter().enumerate() {
                let label = if j == 6 {
                    0
                } else {
                    c ^ usize::from(matches!(j, 1 | 3 | 5 | 8))
                };
                let i = 4 * label + 2 * p;
                let stay = usize::from(counts[a][i + 1] > counts[a][i]);
                assert_eq!(stay, n(r[13 + j]));
                scores[j][c + 2 * (1 - food)] -= i32::from(stay == food);
            }
        })?;
        assert_eq!(records, 64 * 15 * 128);
        assert_eq!(assays.len(), 64 * 15 * 2);
        for (_, s, m) in assays.values() {
            assert_eq!(*m, u64::MAX);
            assert_eq!(*s, [[0; 4]; 9]);
        }
    }
    println!(
        "Stage {stage} {prefix}checked {size} online records and {} roots.",
        roots.len()
    );
    Ok(digest.finalize().into())
}
pub fn audit(stage: usize, data: &Path) -> Result {
    match stage {
        10..=12 => {
            online(stage, data, "")?;
        }
        13 => {
            let r = online(stage, data, "R-")?;
            for p in ["S-", "C-"] {
                assert_eq!(r, online(stage, data, p)?);
            }
        }
        _ => return replay(stage, data),
    }
    Ok(())
}
#[derive(Clone, Copy, Default)]
struct Event {
    delta: i32,
    red: bool,
    pay: i32,
    site: usize,
}
#[derive(Clone, Default)]
struct State {
    e: Evidence,
    errors: VecDeque<f64>,
    recent: VecDeque<Event>,
    energy: i32,
    tokens: i32,
}
pub(super) fn value(e: &Evidence, i: usize) -> f64 {
    let [a, b, c, d] = std::array::from_fn(|j| e[4 * i + j] as f64);
    let total = a + b + c + d + 2.;
    (a + b + 1.) / total * (12. * (b - a) / (a + b + 2.)).max(0.)
        + (c + d + 1.) / total * (12. * (d - c) / (c + d + 2.)).max(0.)
        - 2.
}
fn shuffle(v: &mut [i32; 12], root: usize, t: usize) {
    let mut state = 0x1601000000000000u64 ^ ((root as u64) << 12) ^ (t - 1) as u64;
    for k in (2..=12u64).rev() {
        loop {
            state = state.wrapping_add(0x9e3779b97f4a7c15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
            z ^= z >> 31;
            if z >= k.wrapping_neg() % k {
                v.swap((k - 1) as usize, (z % k) as usize);
                break;
            }
        }
    }
}
impl State {
    fn sensor(&self, stage: usize, arm: &str, key: [usize; 4]) -> (usize, bool) {
        let [root, k, t, pm] = key;
        let tag = &arm[..1];
        let reserve = if stage == 14 && tag == "E" {
            0
        } else {
            [32, 64, 128].iter().filter(|&&x| self.energy > x).count()
        };
        let price = if stage == 14 && tag == "P" { 0 } else { k % 2 };
        let visits = self.e[8 * (1 - pm)..8 * (2 - pm)].iter().sum::<usize>();
        let recent = self.recent.iter().rev().take(11);
        let seen = match (stage, arm) {
            (17, "A") => visits >= 8,
            (17, "H1") => true,
            (17, "D") => recent.clone().any(|e| e.red),
            (17, _) => recent.clone().any(|e| e.site != pm),
            _ => visits >= 8,
        };
        let error = self.errors.iter().sum::<f64>();
        let (bit, code) = if stage == 14 || stage == 15 && tag == "L" {
            (error >= 3.2, usize::from(seen) + usize::from(visits >= 32))
        } else {
            let mut code = 1;
            if self.recent.len() == 12 {
                let running = self.recent.iter().map(|x| x.delta).sum::<i32>();
                if stage == 15 && tag == "B" {
                    code = usize::from(error / 12. >= 0.1) + usize::from(error / 12. >= 0.2);
                } else if stage == 15 || stage == 16 && matches!(tag, "N" | "T") {
                    code = usize::from(running > -12) + usize::from(running >= 12);
                } else if running <= -12 && arm != "A0" {
                    let n = self.recent.iter().filter(|e| e.red).count() as i32;
                    if tag == "C" {
                        code = if running + 4 * price as i32 * n > -12 {
                            0
                        } else {
                            2
                        };
                    } else if (1..12).contains(&n) {
                        let all = self.recent.iter().map(|e| e.pay).sum::<i32>();
                        let paid = if matches!(arm, "P" | "P64" | "Api") {
                            let mut pay = std::array::from_fn(|i| self.recent[i].pay);
                            shuffle(&mut pay, root, t);
                            pay[..n as usize].iter().sum::<i32>()
                        } else {
                            self.recent.iter().filter(|e| e.red).map(|e| e.pay).sum()
                        };
                        let diff = 12 * paid - n * all - 4 * price as i32 * n * (12 - n);
                        code = (1 + diff.signum()) as usize;
                    }
                }
            }
            (seen, code)
        };
        let budget = usize::from(self.tokens > 0) + usize::from(self.tokens > 16);
        (
            ((((reserve * 2 + price) * 2 + usize::from(bit)) * 3 + code) * 3 + budget),
            seen,
        )
    }
}
#[derive(Default)]
struct Expected {
    bouts: usize,
    end: Option<i32>,
    slots: Vec<usize>,
    first_action: Option<bool>,
    remove: Option<usize>,
}
fn replay(stage: usize, data: &Path) -> Result {
    let mut selected = vec![false; 32768];
    let mut info = vec![[0; 3]; 32768];
    let mut expected = HashMap::<Key, Expected>::new();
    let mut lookup = HashMap::new();
    for file in files(data, stage, "lives") {
        rows(file, |_, r| {
            let i = n(r[0]) - base(stage);
            info[i] = [1, 2, 3].map(|j| n(r[j]));
        })?;
    }
    let mut ns = 0;
    for panel in 0..if stage == 14 { 1 } else { 128 } {
        for old in 0..2 {
            for i in (panel * 256..panel * 256 + 256)
                .filter(|&i| info[i][0] == old)
                .take(if stage == 14 { 8 } else { 1 })
            {
                selected[i] = true;
                ns += 1;
                let root = base(stage) + i;
                expected.insert(
                    (root, 8, "A".into()),
                    Expected {
                        bouts: 512,
                        ..Default::default()
                    },
                );
                if stage == 14 {
                    for k in 0..8 {
                        expected.insert(
                            (root, k, "B".into()),
                            Expected {
                                bouts: 32,
                                ..Default::default()
                            },
                        );
                    }
                }
            }
        }
    }
    assert_eq!(ns, if stage == 14 { 16 } else { 256 });
    for file in files(data, stage, "lives") {
        rows(file, |_, r| {
            let root = n(r[0]);
            if selected[root - base(stage)] {
                assert!(
                    expected
                        .insert(
                            (root, n(r[4]), r[5].into()),
                            Expected {
                                bouts: n(r[7]),
                                end: Some(int(r[9])),
                                ..Default::default()
                            }
                        )
                        .is_none()
                );
            }
        })?;
    }
    for file in files(data, stage, "tables") {
        rows(file, |_, r| {
            let s = n(r[3]);
            let act =
                !s.is_multiple_of(3) && r[5].parse::<f64>().unwrap() > r[4].parse::<f64>().unwrap();
            lookup.insert((n(r[0]), r[1].to_owned(), n(r[2]), s), act);
        })?;
    }
    let mut removal = HashMap::new();
    for file in files(data, stage, "forks") {
        rows(file, |_, r| {
            let root = n(r[0]);
            if !selected[root - base(stage)] {
                return;
            }
            let k = n(r[1]);
            if stage == 17 {
                removal.insert((root, k), [int(r[4]), int(r[6])]);
                return;
            }
            if stage != 14 && r[3] != "0" {
                return;
            }
            let col = if stage == 14 { 2 } else { 10 };
            let suffix = if stage == 14 { "" } else { r[2] };
            for (i, a) in ["F", "X", "M"].iter().enumerate() {
                let count = n(r[col + 1 + i]);
                if count == 0 {
                    continue;
                }
                assert!(
                    expected
                        .insert(
                            (root, k, format!("{a}{suffix}")),
                            Expected {
                                bouts: count,
                                first_action: Some(r[col] == "1"),
                                ..Default::default()
                            }
                        )
                        .is_none()
                );
            }
        })?;
    }
    if stage == 17 {
        for file in files(data, stage, "copies") {
            rows(file, |_, r| {
                let root = n(r[0]);
                if !selected[root - base(stage)] {
                    return;
                }
                let k = n(r[1]);
                let remove = match r[2] {
                    "minus" => Some(removal[&(root, k)][0] as usize),
                    "older" => Some(removal[&(root, k)][1] as usize),
                    _ => None,
                };
                for j in [0, 4] {
                    assert!(
                        expected
                            .insert(
                                (root, k + j, r[2].into()),
                                Expected {
                                    bouts: n(r[6 + j]),
                                    end: Some(int(r[7 + j])),
                                    remove,
                                    ..Default::default()
                                }
                            )
                            .is_none()
                    );
                }
            })?;
        }
        for file in files(data, stage, "slots") {
            rows(file, |_, r| {
                let root = n(r[0]);
                if selected[root - base(stage)] {
                    let e = expected.get_mut(&(root, n(r[1]), r[2].into())).unwrap();
                    let mut t = 0;
                    for s in r[3].split_terminator('.') {
                        t += usize::from_str_radix(s, 16).unwrap();
                        e.slots.push(t);
                    }
                }
            })?;
        }
    }
    let count = expected.len();
    let mut total = 0;
    let policies = arms(stage);
    for file in files(data, stage, "trace") {
        let mut worlds = HashMap::<usize, Vec<Option<[usize; 9]>>>::new();
        let mut snapshots = HashMap::<(usize, usize, usize), State>::new();
        let mut acquired = HashMap::<usize, State>::new();
        let mut current = Expected::default();
        let mut state = State::default();
        let mut prev = (0, 0, String::new());
        let mut steps = 0;
        let mut first = 0;
        let mut arm = String::new();
        let mut window = false;
        let mut cross = false;
        let mut forced = HashMap::new();
        rows(file, |_, r| {
            let root = n(r[0]);
            let k = n(r[1]);
            let id = r[2];
            let i = root - base(stage);
            let [old, pol, b] = info[i];
            let t = n(r[3]);
            let s = n(r[4]);
            let before = int(r[5]);
            let after = int(r[6]);
            let pm = n(r[7]);
            let pc = n(r[8]);
            let m = n(r[9]);
            let c = n(r[10]);
            let pulse = n(r[11]);
            let pay = int(r[12]);
            let stay = int(r[13]);
            let protected = k == 8 || stage == 14 && id == "B";
            if root != prev.0 || k != prev.1 || id != prev.2 {
                assert_eq!(steps, current.bouts, "truncated {prev:?}");
                prev = (root, k, id.into());
                current = expected
                    .remove(&prev)
                    .unwrap_or_else(|| panic!("unexpected history {prev:?}"));
                steps = 0;
                first = 1;
                window = current.first_action.is_some();
                cross = stage == 17 && k != 8 && !policies.contains(&id);
                arm = id.into();
                state = if k == 8 {
                    worlds.insert(root, vec![None; 4097]);
                    State::default()
                } else if cross {
                    first = b;
                    let donor = if id.len() == 2 {
                        arm = id[1..].into();
                        usize::from(id.starts_with('H'))
                    } else {
                        arm = "H".into();
                        1
                    };
                    let mut st = snapshots[&(root, k, donor)].clone();
                    if let Some(cell) = current.remove {
                        assert!(st.e[cell] > 0);
                        st.e[cell] -= 1;
                    }
                    st
                } else if window {
                    arm = policies[0].to_owned();
                    let offset = if stage == 14 { 32 } else { n(&id[1..]) };
                    first = if stage == 14 { 33 } else { b + offset };
                    snapshots[&(root, k, offset)].clone()
                } else {
                    let mut st = acquired[&root].clone();
                    st.energy = 64 + 128 * ((k / 2) % 2) as i32;
                    st.tokens = 64;
                    if stage >= 15 && !(stage == 15 && arm.starts_with('L')) {
                        st.errors.clear();
                    }
                    st
                };
            }
            steps += 1;
            assert_eq!(t, first + steps - 1, "{prev:?}");
            let red = m != pm;
            let fee = 4 * (k % 2) as i32 * i32::from(red);
            if stage == 17 {
                let mut best = 2 * n(r[15]) + n(r[16]);
                for j in [best ^ 1, best ^ 2, best ^ 3] {
                    if value(&state.e, j) > value(&state.e, best) {
                        best = j;
                    }
                }
                assert_eq!(best, 2 * pm + pc, "{prev:?} t={t}");
            }
            if k != 8 {
                let signature = std::array::from_fn(|j| n(r[14 + j]));
                assert_eq!(
                    *worlds.get_mut(&root).unwrap()[t].get_or_insert(signature),
                    signature
                );
            }
            if !protected {
                assert!(before > 0);
                assert_eq!(state.energy, before);
                if stage == 17 && t == b && matches!(id, "A" | "H") {
                    snapshots.insert((root, k, usize::from(id == "H")), state.clone());
                }
                if matches!(stage, 15 | 16) && id == policies[0] && (t == b + 12 || t == b + 48) {
                    snapshots.insert((root, k, t - b), state.clone());
                }
                let learned = match stage {
                    14 => "LEP",
                    15 => "TLBN",
                    16 => "APCTN",
                    _ => "",
                };
                let tag = if stage == 17 { arm.as_str() } else { &arm[..1] };
                let controlled = if stage == 17 {
                    matches!(tag, "H" | "A" | "H1" | "D")
                } else {
                    learned.contains(tag)
                };
                if controlled || stage == 17 {
                    let (row, seen) = state.sensor(stage, &arm, [root, k, t, pm]);
                    assert_eq!(row, s, "{prev:?} t={t}");
                    if controlled {
                        let epoch = if arm.ends_with("64") { 64 } else { 256 };
                        let mut action = lookup[&(i / 256, tag.to_owned(), epoch, s)];
                        if window && steps == 1 {
                            assert_eq!(current.first_action, Some(action));
                            action = !id.starts_with('F');
                            if action {
                                let observed = [pm, pc, m, c, pulse, after as usize, stay as usize];
                                assert_eq!(
                                    *forced.entry((root, k, t)).or_insert(observed),
                                    observed
                                );
                            }
                        }
                        assert_eq!(action, red, "{prev:?} t={t}");
                    }
                    if arm == "K" {
                        assert_eq!(red, !seen && state.tokens > 0);
                    }
                }
                if arm == "G" {
                    assert!(!red);
                }
                if stage == 17 && !cross {
                    assert_eq!(red, current.slots.binary_search(&t).is_ok());
                }
                if !red && arm != "S" {
                    assert_eq!(c, pc);
                }
                state.tokens -= i32::from(red);
                assert!(state.tokens >= 0);
                state.energy = (before - 2 - fee).max(0);
                if state.energy == 0 {
                    assert_eq!((pulse, pay, stay, after), (2, 0, 0, 0));
                    assert_eq!(steps, current.bouts);
                }
            }
            if protected || state.energy > 0 {
                let site = 17 + 3 * (m ^ n(r[14]));
                let food = n(r[site]);
                let control = old ^ usize::from(k < 4 && t >= b);
                assert_eq!(
                    pulse,
                    food ^ (if m == control { c } else { n(r[site + 1]) }) ^ pol ^ n(r[site + 2])
                );
                assert_eq!(pay, 24 * food as i32 - 12);
                let j = 8 * m + 4 * c + 2 * pulse;
                let bad = state.e[j];
                let good = state.e[j + 1];
                assert_eq!(stay, i32::from(good > bad));
                if !(window && id.starts_with('M') && steps == 1) {
                    state.e[j + food] += 1;
                    if stage == 14 || stage == 15 && (protected || arm.starts_with(['B', 'L'])) {
                        let len = if stage == 15 && arm.starts_with('B') {
                            12
                        } else {
                            16
                        };
                        if state.errors.len() == len {
                            state.errors.pop_front();
                        }
                        state.errors.push_back(
                            (food as f64 - (good + 1) as f64 / (good + bad + 2) as f64).powi(2),
                        );
                    }
                }
                if !protected {
                    state.energy = (state.energy + stay * pay).clamp(0, 256);
                    assert_eq!(after, state.energy);
                    if state.recent.len() == 12 {
                        state.recent.pop_front();
                    }
                    state.recent.push_back(Event {
                        delta: after - before + if arm.starts_with('N') { fee } else { 0 },
                        red,
                        pay: pay * stay,
                        site: m,
                    });
                }
            }
            if steps == current.bouts {
                if k == 8 {
                    acquired.insert(root, state.clone());
                }
                if stage == 14 && id == "B" {
                    snapshots.insert((root, k, 32), state.clone());
                }
                if let Some(end) = current.end {
                    assert_eq!(end, state.energy);
                }
            }
        })
        .map(|z| total += z)?;
        assert_eq!(steps, current.bouts);
    }
    assert!(expected.is_empty(), "{} missing histories", expected.len());
    println!("Stage {stage} checked {total} attempts in {count} histories on {ns} roots.");
    Ok(())
}
