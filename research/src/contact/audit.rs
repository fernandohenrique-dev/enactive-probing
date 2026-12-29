use super::*;
const N: usize = 32768;
type Life = [i32; 29];
type Checks = [[i32; 7]; 6];
type Events = [u16; 48];
type Masks = [[u64; 64]; 2];
const ARMSIZE: usize = 4096;

fn read_table<const K: usize>(p: PathBuf, size: usize) -> Result<Vec<[i32; K]>> {
    let mut v = Vec::with_capacity(size);
    assert_eq!(
        rows(p, |_, r| {
            assert_eq!(r.len(), K);
            v.push(std::array::from_fn(|i| int(r[i])));
        })?,
        size
    );
    Ok(v)
}
fn add(all: &mut Totals, panel: usize, key: String, num: i32, den: i32) {
    let cell = &mut all
        .secondary
        .entry(key)
        .or_insert_with(|| vec![[0; 2]; 128])[panel];
    cell[0] += i64::from(num);
    cell[1] += i64::from(den);
}
fn tally(all: &mut Totals, key: String) {
    *all.counts.entry(key).or_default() += 1;
}
fn mask(s: &str) -> [u64; 64] {
    let mut bits = [0; 64];
    assert!(s.len() <= 1024 && s.len().is_multiple_of(16));
    for (i, v) in s.as_bytes().chunks_exact(16).enumerate() {
        bits[i] = u64::from_str_radix(std::str::from_utf8(v).unwrap(), 16).unwrap();
    }
    bits
}
fn count(bits: &[u64; 64], end: usize) -> i32 {
    let full = bits[..end / 64].iter().map(|x| x.count_ones()).sum::<u32>();
    let tail = if end.is_multiple_of(64) {
        0
    } else {
        (bits[end / 64] & ((1u64 << (end % 64)) - 1)).count_ones()
    };
    (full + tail) as i32
}
fn bit(e: u16, j: u32) -> i32 {
    i32::from((e >> j) & 1)
}
fn physical(e: u16) -> u16 {
    e & !2
}
fn prefix(z: &Life) -> String {
    format!("{},{}", ARMS[z[9] as usize], z[8])
}
const PHASE: [&str; 18] = [
    "positions",
    "dead_positions",
    "planned",
    "dead_planned",
    "empty_planned",
    "declined",
    "accepted",
    "blocked",
    "ordinary",
    "fatal_debit",
    "observed",
    "fatal_settlement",
    "ordinary_alt",
    "redirect_alt",
    "redirect_old",
    "base",
    "surcharge",
    "settlement",
];
fn window(all: &mut Totals, i: usize, z: &Life, a: &Checks, events: &Events, masks: &Masks) {
    let mut energy = z[10];
    let mut tokens = z[11];
    let mut first = None;
    let mut phases = [[0; 18]; 2];
    let mut trigger = [-1; 5];
    let mut last = None;
    let mut repeated = 0;
    let mut second = None;
    let mut empty_repeat = 0;
    let mut entered = 0;
    let mut death = None;
    let fee = 4 * (z[5] % 2);
    let key = prefix(z);
    for (off, &e) in events.iter().enumerate() {
        let t = off as i32;
        let post = first.is_some();
        let open =
            matches!(off, 0 | 9 | 18 | 27 | 36) || if post { z[9] >= 2 } else { z[9] % 2 == 1 };
        assert_eq!(bit(e, 1) == 1, open);
        let phase = &mut phases[usize::from(post)];
        phase[0] += 1;
        phase[2] += i32::from(open);
        assert_eq!(bit(e, 0) == 1, energy > 0);
        assert_eq!(energy > 0, z[16] == 0 || z[13] >= z[4] + t);
        if energy == 0 {
            assert_eq!(physical(e), 0);
            phase[1] += 1;
            phase[3] += i32::from(open);
            continue;
        }
        entered |= i32::from(post);
        let request = bit(e, 2);
        let red = bit(e, 3) ^ bit(e, 5);
        assert_eq!(red, request * i32::from(open));
        if tokens == 0 {
            assert_eq!(request, 0);
        }
        if red == 0 {
            assert_eq!(bit(e, 4), bit(e, 6));
        }
        phase[4] += i32::from(open && tokens == 0);
        phase[5] += i32::from(open && tokens > 0 && request == 0);
        phase[6] += red;
        phase[7] += request - red;
        phase[8] += 1 - red;
        let before = energy;
        let pre_tokens = tokens;
        tokens -= red;
        let charge = (2 + red * fee).min(energy);
        energy -= charge;
        phase[15] += 2;
        phase[16] += charge - 2;
        let observed = bit(e, 7);
        assert_eq!(observed == 1, energy > 0);
        let new = bit(e, 5) != z[2];
        for (route, mask) in masks.iter().enumerate() {
            assert_eq!(
                (mask[0] >> off) & 1,
                u64::from(observed == 1 && new && route == red as usize)
            );
        }
        let pay = 12 * (2 * bit(e, 9) - 1) * bit(e, 10);
        let end = (energy + pay).clamp(0, 256);
        phase[17] += end - energy;
        energy = end;
        phase[9] += 1 - observed;
        phase[10] += observed;
        phase[11] += bit(e, 11);
        assert_eq!(bit(e, 11) == 1, observed == 1 && energy == 0);
        if energy == 0 {
            death = Some(t);
            assert_eq!((z[13], z[16]), (z[4] + t, 1 + observed));
        }
        if red == 1 && !new {
            phase[14] += 1;
        }
        if new && observed == 1 {
            phase[12 + red as usize] += 1;
            if let Some(previous) = last {
                repeated += 1;
                empty_repeat += i32::from(pre_tokens == 0);
                second.get_or_insert(t);
                tally(all, format!("gap,{key},bouts,{}", t - previous));
            } else {
                first = Some(t);
                trigger = [energy, tokens, before, pre_tokens, e as i32];
            }
            last = Some(t);
        }
        if off == 11 || off == 35 {
            let row = a[if off == 11 { 1 } else { 2 }];
            assert_eq!((energy, tokens), (row[3], row[4]));
        }
    }
    assert_eq!(first.unwrap_or(-1), z[23]);
    assert_eq!(trigger, z[24..29]);
    assert_eq!((energy, tokens), (a[3][3], a[3][4]));
    assert_eq!(phases[0][0] + phases[1][0], 48);
    assert_eq!(a[3][5] + a[3][6], repeated + i32::from(first.is_some()));
    let total_cost = phases.iter().map(|v| v[15] + v[16]).sum();
    for (phase, v) in phases.iter().enumerate() {
        assert_eq!(v[2], v[3] + v[4] + v[5] + v[6]);
        assert_eq!(v[0], v[1] + v[6] + v[8]);
        assert_eq!(v[0] - v[1], v[9] + v[10]);
        for (name, &value) in PHASE.iter().zip(v) {
            add(all, i, format!("{key},phase{phase}_{name}"), value, 1);
        }
        add(
            all,
            i,
            format!("{key},phase{phase}_available"),
            v[5] + v[6],
            1,
        );
        add(
            all,
            i,
            format!("{key},phase{phase}_reserve_change"),
            v[17] - v[15] - v[16],
            1,
        );
    }
    let contact = i32::from(first.is_some());
    let reached = trigger[0] > 0;
    let at = first.unwrap_or(-1);
    let later = if contact == 1 { 47 - at } else { 0 };
    let reason = match (first, z[10], energy) {
        (None, 0, _) => "entry_death",
        (None, _, 0) => "later_death",
        (None, _, _) => "alive_no_contact",
        _ if !reached => "fatal_contact",
        (_, _, 0) => "died_after_contact",
        _ => "alive_after_contact",
    };
    tally(all, format!("status,{key},entry_to_48,{reason}"));
    tally(all, format!("first,{key},offset,{at}"));
    if contact == 1 {
        tally(all, format!("repeats,{key},count,{repeated}"));
    }
    for j in [0, 11, 35, 47] {
        add(
            all,
            i,
            format!("{key},contact_by_offset_{j}"),
            i32::from(first.is_some_and(|t| t <= j)),
            1,
        );
        add(
            all,
            i,
            format!("{key},competing_death_by_offset_{j}"),
            i32::from(contact == 0 && (z[10] == 0 || death.is_some_and(|t| t <= j))),
            1,
        );
    }
    for (metric, num, den) in [
        ("first_offset_given_contact", at.max(0), contact),
        ("contact", contact, 1),
        ("survived_contact", i32::from(reached), 1),
        ("later_live_decision", entered, 1),
        ("tokens_after_contact", trigger[1].max(0), 1),
        ("reserve_after_contact", trigger[0].max(0), 1),
        ("contact_with_tokens", i32::from(trigger[1] > 0), 1),
        ("next_debit_affordable", i32::from(trigger[0] > 2 + fee), 1),
        (
            "contact_eligible",
            i32::from(entered == 1 && trigger[1] > 0),
            1,
        ),
        ("future_U_slots", later, 1),
        (
            "future_E_slots",
            [0, 9, 18, 27, 36]
                .into_iter()
                .filter(|&t| t > at && contact == 1)
                .count() as i32,
            1,
        ),
        ("repeat_with_empty_budget", empty_repeat, 1),
        ("repeat_count", repeated, 1),
        ("second_contact", i32::from(second.is_some()), 1),
        (
            "second_gap_given_second",
            second.map_or(0, |t| t - at),
            i32::from(second.is_some()),
        ),
        ("contact_and_alive48", contact * i32::from(energy > 0), 1),
        ("lifetime_given_contact", contact * z[13], contact),
        ("window_charges", total_cost, 1),
        ("window_tokens_spent", z[11] - tokens, 1),
        ("reserve48", energy, 1),
        ("tokens48", tokens, 1),
        ("total_charges", z[17] + z[18], 1),
        ("lifetime_bouts", z[13], 1),
        ("terminal_reserve", z[14], 1),
        ("end_survival", i32::from(z[16] == 0), 1),
        ("death_debit", i32::from(z[16] == 1), 1),
        ("death_settlement", i32::from(z[16] == 2), 1),
    ] {
        add(all, i, format!("{key},{metric}"), num, den);
    }
}
fn paired(
    all: &mut Totals,
    panel: usize,
    life: &[Life],
    assay: &[Checks],
    events: &[Events],
    masks: &[Masks],
    checks: &[[i32; 7]],
) {
    for start in (0..N).step_by(4) {
        for j in 0..2 {
            let id = start + j;
            let z = life[id];
            let other = life[id + 2];
            let check = checks[start / 2 + j];
            let name = if j == 0 { "E" } else { "U" };
            let key = format!("{name},{}", z[8]);
            assert_eq!(&z[23..], &other[23..]);
            let diff = events[id]
                .iter()
                .zip(events[id + 2])
                .position(|(&a, b)| physical(a) != physical(b));
            if let Some(t) = diff {
                assert!(z[23] >= 0 && (t as i32) > z[23] && z[24] > 0 && z[25] > 0);
                assert_eq!(events[id][t] & 31, events[id + 2][t] & 31 & !2);
                assert_eq!(events[id + 2][t] & 6, 6);
            } else {
                assert_eq!(&z[10..], &other[10..]);
                assert_eq!(masks[id], masks[id + 2]);
                for (a, b) in assay[id].iter().zip(&assay[id + 2]) {
                    assert_eq!(a[2..], b[2..]);
                }
            }
            let covered = diff.map_or(z[13] - z[12], |t| t as i32);
            assert_eq!(
                check,
                [
                    start as i32,
                    j as i32,
                    z[23],
                    diff.map_or(-1, |t| t as i32),
                    covered,
                    i32::from(z[25] == 0),
                    i32::from(diff.is_none())
                ]
            );
            let eligible = z[24] > 0 && z[23] < 47 && z[25] > 0;
            for (label, include) in [("contact", z[23] >= 0), ("eligible", eligible)] {
                for (m, v) in [
                    ("switch", other[22] - z[22]),
                    (
                        "survival48",
                        i32::from(assay[id + 2][3][3] > 0) - i32::from(assay[id][3][3] > 0),
                    ),
                    (
                        "end_survival",
                        i32::from(other[16] == 0) - i32::from(z[16] == 0),
                    ),
                ] {
                    add(
                        all,
                        panel,
                        format!("{key},post_{m}_given_{label}"),
                        100 * v * i32::from(include),
                        i32::from(include),
                    );
                }
            }
            for (label, yes) in [
                ("all", true),
                ("absent", z[23] < 0),
                ("offset0", z[23] == 0),
                ("offset47", z[23] == 47),
                ("zero_tokens", z[25] == 0),
                ("last_token", z[25] == 0 && z[27] == 1),
                ("fatal_contact", z[24] == 0),
                ("full_identity", diff.is_none()),
            ] {
                if yes {
                    tally(all, format!("agreement,{key},pairs,{label}"));
                }
            }
            add(all, panel, format!("{key},equal_bouts"), covered, 1);
        }
    }
}

fn validate_contrasts(d: [i64; 4]) {
    let [ee, ue, eu, uu] = d;
    let (b0, b1, c0, c1) = (ue - ee, uu - eu, eu - ee, uu - ue);
    let (b, c) = (b0 + b1, c0 + c1);
    assert_eq!(c - b, 2 * (eu - ue));
    assert_eq!(b + c, 2 * (uu - ee));
    assert_eq!(b1 - b0, c1 - c0);
    assert_eq!(c1 - c0, uu - eu - ue + ee);
}
pub(super) fn panel(dir: &Path, i: usize, bench: bool, all: &mut Totals) -> Result {
    let path = |name: &str| dir.join(format!("{i:03}-{name}.csv.gz"));
    let l = read_table::<29>(path("life"), N)?;
    let checks = read_table::<7>(path("checks"), N / 2)?;
    let mut assays = vec![[[0; 7]; 6]; N];
    assert_eq!(
        rows(path("assays"), |line, r| {
            let id = line / 24 * 4 + line % 4;
            let cp = line / 4 % 6;
            assert_eq!((n(r[0]), n(r[1])), (id, cp));
            assays[id][cp] = std::array::from_fn(|k| int(r[k]));
        })?,
        N * 6
    );
    let mut events = vec![[0; 48]; N];
    let mut masks = vec![[[0; 64]; 2]; N];
    assert_eq!(
        rows(path("positions"), |id, r| {
            assert_eq!(n(r[0]), id);
            assert_eq!(r[1].len(), 144);
            for (t, chunk) in r[1].as_bytes().chunks_exact(3).enumerate() {
                events[id][t] =
                    u16::from_str_radix(std::str::from_utf8(chunk).unwrap(), 16).unwrap();
            }
        })?,
        N
    );
    assert_eq!(
        rows(path("visits"), |id, r| {
            assert_eq!(n(r[0]), id);
            masks[id] = [mask(r[1]), mask(r[2])];
        })?,
        N
    );
    let mut cells = [0; 4];
    let mut sample = [None; 2];
    let base = if bench { 50_000_000 } else { 40_000_000 };
    let mut sums = [[[0i64; 8]; 4]; 11];
    for (id, z) in l.iter().enumerate() {
        let ix = id as i32;
        assert_eq!(
            [z[0], z[1], z[5], z[6], z[7], z[8], z[9]],
            [
                ix,
                base + (256 * i + id / 128) as i32,
                ix / 32 % 4,
                ix / 16 % 2,
                ix / 8 % 2,
                ix / 4 % 2,
                ix % 4
            ]
        );
        if id % 128 == 0 {
            cells[(2 * z[2] + z[3]) as usize] += 1;
            sample[z[2] as usize].get_or_insert(z[1]);
        }
        assert_eq!(z[1..5], l[id / 128 * 128][1..5]);
        assert!((1..=256).contains(&z[4]));
        assert_eq!(z[10..13], l[id / 16 * 16][10..13]);
        assert_eq!(z[12], z[13].min(z[4] - 1));
        assert!((1..=4096).contains(&z[13]));
        let dead = z[14] == 0;
        assert_eq!(
            z[16],
            if !dead {
                0
            } else if z[20] == z[13] {
                2
            } else {
                1
            }
        );
        assert_eq!(z[13] - z[20], i32::from(z[16] == 1));
        assert!(dead || z[13] == 4096);
        let reserve = if z[5] < 2 { 64 } else { 192 };
        assert_eq!(z[14], reserve - z[17] - z[18] + z[19]);
        assert_eq!(z[17], 2 * z[13]);
        assert_eq!(z[18] + z[21], (64 - z[15]) * 4 * (z[5] % 2));
        assert!(z[21] == 0 || z[16] == 1);
        let a = &assays[id];
        let initial = a[0][2];
        assert_eq!(initial, assays[id / 16 * 16][0][2]);
        assert_eq!(a[0][3..5], z[10..12]);
        assert_eq!(a[5][3..5], z[14..16]);
        window(all, i, z, a, &events[id], &masks[id]);
        for (j, cp) in [0, 12, 36, 48, 256, 4097 - z[4]].into_iter().enumerate() {
            let row = a[j];
            let alive = !dead || z[13] >= z[4] + cp;
            assert_eq!(row[3] > 0, alive);
            assert_eq!(row[2] >= 0, alive);
            assert!((-1..=32).contains(&row[2]));
            let visits = masks[id].map(|m| count(&m, cp as usize));
            assert_eq!(visits, row[5..7]);
            let sw = i32::from((0..16).contains(&initial) && row[2] > 16 && row[5] + row[6] > 0);
            if j == 3 {
                assert_eq!(sw, z[22]);
            }
            tally(all, format!("preference,{},{j},{}", prefix(z), row[2]));
            for (label, value) in [
                ("alive", i32::from(alive)),
                ("switch", sw),
                ("feedback", row[5] + row[6]),
            ] {
                add(all, i, format!("{},cp{j}_{label}", prefix(z)), value, 1);
            }
        }
        if z[8] == 1 {
            let r = l[id - 4];
            let rev = assays[id - 4][3];
            let signed = r[22] * i32::from((0..16).contains(&a[3][2]))
                - z[22] * i32::from((0..16).contains(&rev[2]));
            for g in [0, 1 + z[6] * 2 + z[7], 5 + z[2], 7 + z[5]] {
                let totals = &mut sums[g as usize][z[9] as usize];
                for (s, val) in totals.iter_mut().zip([
                    1,
                    r[22],
                    z[22],
                    i32::from(rev[3] > 0),
                    i32::from(a[3][3] > 0),
                    r[13],
                    z[13],
                    signed,
                ]) {
                    *s += i64::from(val);
                }
            }
        }
        if id % 8 == 7 {
            validate_contrasts(std::array::from_fn(|j| {
                i64::from(l[id - 7 + j][22] - l[id - 3 + j][22])
            }));
        }
    }
    assert_eq!(cells, [64; 4]);
    for group in sums {
        validate_contrasts(group.map(|arm| arm[1] - arm[2]));
    }
    assert!(sums[0].iter().all(|a| a[0] == ARMSIZE as i64));
    paired(all, i, &l, &assays, &events, &masks, &checks);
    trace(
        path("trace"),
        sample.map(Option::unwrap),
        &l,
        &events,
        &masks,
    )?;
    all.panels.push(sums);
    Ok(())
}
fn trace(
    path: PathBuf,
    sample: [i32; 2],
    l: &[Life],
    events: &[Events],
    masks: &[Masks],
) -> Result {
    let mut acquisition = [0; 2];
    let mut pre = BTreeMap::new();
    let mut seen = vec![[0; 3]; N];
    rows(path, |_, r| {
        let root = int(r[0]);
        let idx = sample.iter().position(|v| *v == root).unwrap();
        let k = n(r[1]);
        let tag = r[2];
        let t = int(r[3]);
        if tag == "A" {
            acquisition[idx] += 1;
            assert_eq!(t, acquisition[idx]);
            return;
        }
        let red = i32::from(r[7] != r[9]);
        let before = int(r[5]);
        let after = int(r[6]);
        let energy = (before - 2 - 4 * (k as i32 % 2) * red).max(0);
        assert_eq!(energy == 0, r[11] == "2");
        assert_eq!((energy + int(r[12]) * int(r[13])).clamp(0, 256), after);
        if tag.starts_with("prefix") {
            let x = usize::from(tag == "prefixH");
            let p = pre
                .entry((root, k, x))
                .or_insert([0, if k >= 2 { 192 } else { 64 }, 64]);
            assert_eq!((p[0] + 1, p[1]), (t, before));
            *p = [t, after, p[2] - red];
            return;
        }
        let mut parts = tag.split('-');
        let x = n(parts.next().unwrap());
        let c = n(parts.next().unwrap());
        let label = parts.next().unwrap();
        let arm = ARMS.iter().position(|s| *s == label).unwrap();
        let id = (root - l[0][1]) as usize * 128 + k % 4 * 32 + x * 16 + c * 8 + k / 4 * 4 + arm;
        let z = l[id];
        let v = &mut seen[id];
        assert_eq!(t, z[4] + v[0]);
        assert_eq!(before, if v[0] == 0 { z[10] } else { v[1] });
        let off = v[0] as usize;
        if off < 48 {
            let e = events[id][off];
            assert_eq!(
                [3, 4, 5, 6].map(|b| bit(e, b)),
                [7, 8, 9, 10].map(|j| int(r[j]))
            );
            if energy > 0 {
                assert_eq!(
                    [8, 9, 10].map(|b| bit(e, b)),
                    [int(r[11]), i32::from(int(r[12]) > 0), int(r[13])]
                );
            }
        }
        for (route, mask) in masks[id].iter().enumerate() {
            assert_eq!(
                (mask[off / 64] >> (off % 64)) & 1,
                u64::from(energy > 0 && int(r[9]) != z[2] && route == red as usize)
            );
        }
        *v = [v[0] + 1, after, v[2] + red];
    })?;
    assert_eq!(acquisition, [512; 2]);
    for (id, z) in l.iter().enumerate().filter(|(_, z)| sample.contains(&z[1])) {
        let entry = pre
            .get(&(z[1], z[5] as usize, z[6] as usize))
            .copied()
            .unwrap_or([0, if z[5] >= 2 { 192 } else { 64 }, 64]);
        assert_eq!(entry, [z[12], z[10], z[11]]);
        let v = seen[id];
        assert_eq!((z[12] + v[0], z[11] - v[2]), (z[13], z[15]));
        assert_eq!(if v[0] == 0 { z[10] } else { v[1] }, z[14]);
    }
    Ok(())
}
