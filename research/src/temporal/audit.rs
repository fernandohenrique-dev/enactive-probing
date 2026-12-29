use super::*;
use std::collections::BTreeMap;
type V = [i32; 7];
const LEN: usize = 32768;
const SLOTS: [[i32; 5]; 3] = [[0, 9, 18, 27, 36], [0, 6, 18, 30, 36], [0, 12, 18, 24, 36]];
pub(super) const GROUPS: [&str; 13] = [
    "pooled",
    "AA",
    "AH",
    "HA",
    "HH",
    "incoming_A",
    "incoming_H",
    "old_A",
    "old_B",
    "low_free",
    "low_paid",
    "high_free",
    "high_paid",
];
pub(super) type Panel = [[[i64; 8]; 4]; 13];
#[derive(Default)]
pub(super) struct Summary {
    // Keep numeric keys inside the event loops.
    checkpoints: BTreeMap<[i32; 5], [i64; 6]>,
    slots: BTreeMap<[i32; 6], i64>,
    banks: BTreeMap<[i32; 6], i64>,
    costs: BTreeMap<[i32; 4], [i64; 25]>,
    memory: BTreeMap<[i32; 8], i64>,
}
impl Summary {
    pub(super) fn save(&self, out: &Path) -> Result {
        fn key(k: &[i32]) -> String {
            k.iter().map(i32::to_string).collect::<Vec<_>>().join(",")
        }
        for (name, head, values) in [
            (
                "offer-counts",
                "controller,schedule,world,offset,status,observation",
                &self.slots,
            ),
            (
                "preference-transitions",
                "controller,schedule,world,checkpoint,initial_new_choices,final_new_choices",
                &self.banks,
            ),
        ] {
            let mut f = output(&out.join(format!("{name}.csv")))?;
            writeln!(f, "{head},cases")?;
            for (k, v) in values {
                writeln!(f, "{},{v}", key(k))?;
            }
            f.flush()?;
        }
        let mut cp = output(&out.join("checkpoints.csv"))?;
        writeln!(
            cp,
            "history,controller,schedule,world,checkpoint,assigned,alive,strict_switch,observed_new,ordinary_new,redirect_new"
        )?;
        for (k, v) in &self.checkpoints {
            writeln!(
                cp,
                "{},{}",
                key(k),
                v.iter().map(i64::to_string).collect::<Vec<_>>().join(",")
            )?;
        }
        cp.flush()?;
        let mut f = output(&out.join("memory-at-offers.csv"))?;
        writeln!(
            f,
            "controller,schedule,world,offset,previous_observation_window,proposal_alternative_window,new_marker_window,return_reason,cases"
        )?;
        for (k, v) in &self.memory {
            writeln!(f, "{},{v}", key(k))?;
        }
        f.flush()?;
        let mut f = output(&out.join("encounters.csv"))?;
        writeln!(
            f,
            "history,controller,schedule,world,assigned,alive_entry,window_redirects,blocked,window_base,window_fee,window_settlement,ordinary_feedback,redirect_feedback,ordinary_new,redirect_new,nonoffer_ordinary_new,empty_budget_attempts,any_new_48,first_latency_sum_48,any_new_end,no_second_given_first_end,repeat_gaps,gap_sum,alive48,alive_end,total_bouts,death_debit,death_settlement,remaining_tokens_end"
        )?;
        for (k, v) in &self.costs {
            writeln!(
                f,
                "{},{}",
                key(k),
                v.iter().map(i64::to_string).collect::<Vec<_>>().join(",")
            )?;
        }
        f.flush()?;
        Ok(())
    }
}
fn table<const W: usize>(path: PathBuf) -> Result<Vec<[i32; W]>> {
    let mut data = Vec::with_capacity(LEN);
    rows(path, |_, r| {
        assert_eq!(r.len(), W);
        data.push(std::array::from_fn(|i| int(r[i])));
    })?;
    Ok(data)
}
fn window(rank: i32, event: i32) -> i32 {
    if event <= 0 {
        -1
    } else {
        match rank - event + 1 {
            1..=11 => 0,
            12 => 1,
            13.. => 2,
            _ => panic!("future observation"),
        }
    }
}
pub(super) fn panel(dir: &Path, i: usize, base: i32, summary: &mut Summary) -> Result<Panel> {
    let path = |name: &str| dir.join(format!("{i:03}-{name}.csv.gz"));
    let l = table::<29>(path("life"))?;
    let v = table::<13>(path("visits"))?;
    let a = table::<7>(path("assays"))?;
    let o = table::<5>(path("outcomes"))?;
    assert_eq!([l.len(), v.len(), o.len(), a.len() / 6], [LEN; 4]);
    let mut sums = [[[0i64; 8]; 4]; 13];
    let mut sample = [None; 2];
    let mut cells = [0; 4];
    for id in 0..LEN {
        let z = l[id];
        let e = v[id];
        let result = o[id];
        let cp = &a[id * 6..id * 6 + 6];
        let [resource, x, c, arm, w] = [5, 6, 7, 8, 9].map(|j| z[j]);
        let root = base + (256 * i + id / 128) as i32;
        let b = z[4];
        let ix = id as i32;
        assert_eq!(
            [z[0], e[0], result[0], z[1], resource, x, c, arm, w],
            [
                ix,
                ix,
                ix,
                root,
                ix / 32 % 4,
                ix / 16 % 2,
                ix / 8 % 2,
                ix / 2 % 4,
                ix % 2
            ]
        );
        if id % 128 == 0 {
            cells[(2 * z[2] + z[3]) as usize] += 1;
            sample[z[2] as usize].get_or_insert(root);
        }
        assert_eq!(&z[1..5], &l[id / 128 * 128][1..5]);
        let sibling = l[id / 16 * 16];
        assert_eq!(&z[10..13], &sibling[10..13]);
        let reserve = if resource >= 2 { 192 } else { 64 };
        let price = 4 * (resource % 2);
        let dead = z[14] == 0;
        let bouts = z[13];
        let observations = z[20];
        let cause = if !dead {
            0
        } else if bouts == observations {
            2
        } else {
            1
        };
        assert_eq!(cause, z[16]);
        assert_eq!(observations, bouts - i32::from(cause == 1));
        assert_eq!(z[14], reserve - z[17] - z[18] + z[19]);
        assert_eq!(2 * bouts + (64 - z[15]) * price - z[28], z[17] + z[18]);
        assert_eq!(z[17], 2 * bouts); // the inherited reserve and all transactions are even
        assert!(z[28] == 0 || cause == 1);
        assert!(dead || bouts == 4096);
        assert_eq!(e[5], (e[3] + e[4] - 1).max(0));
        assert_eq!(e[6], e[2] - e[1]);
        assert_eq!(e[1] > 0, e[3] + e[4] > 0);
        let initial = cp[0][2];
        let finalpref = cp[3][2];
        assert_eq!(initial, a[id / 16 * 16 * 6][2]);
        for (j, row) in cp.iter().enumerate() {
            let time = [b, b + 12, b + 36, b + 48, b + 256, 4097][j];
            let live = !dead || bouts >= time;
            assert_eq!(
                (row[0], row[1], row[2] >= 0, row[3] > 0),
                (ix, j as i32, live, live)
            );
            assert_eq!(row[5] + row[6] > 0, e[1] > 0 && e[1] < time);
            let cp_sum = summary
                .checkpoints
                .entry([x, c, arm, w, j as i32])
                .or_default();
            let observed = row[5] + row[6] > 0;
            let switched = (0..16).contains(&initial) && observed && row[2] > 16;
            for (sum, v) in cp_sum.iter_mut().zip([
                1,
                live as i32,
                switched as i32,
                observed as i32,
                row[5],
                row[6],
            ]) {
                *sum += i64::from(v);
            }
            *summary
                .banks
                .entry([c, arm, w, j as i32, initial, row[2]])
                .or_default() += 1;
        }
        assert_eq!((cp[0][3], cp[0][4]), (z[10], z[11]));
        assert_eq!((cp[5][3], cp[5][4]), (z[14], z[15]));
        assert_eq!(&cp[3][5..7], &e[9..11]);
        assert_eq!(&cp[5][5..7], &e[3..5]);
        assert_eq!(z[22], cp[0][4] - cp[3][4]);
        assert_eq!(cp[3][3], z[10] - z[23] - z[24] + z[25]);
        assert_eq!(z[26] + z[27], (observations.min(b + 47) - z[12]).max(0));
        let sw = (0..16).contains(&initial) && e[1] >= b && e[1] < b + 48 && finalpref > 16;
        assert_eq!(
            (result[1], result[2], result[3]),
            (sw as i32, (finalpref >= 0) as i32, bouts)
        );
        let other = (id ^ 1) * 6 + 3;
        let pairscore = i32::from(sw && (0..16).contains(&a[other][2]));
        if w == 1 {
            let r = id - 1;
            let rev = &a[r * 6 + 3];
            let r_switch =
                (0..16).contains(&initial) && v[r][1] >= b && v[r][1] < b + 48 && rev[2] > 16;
            let signed = i32::from(r_switch && (0..16).contains(&finalpref)) - pairscore;
            assert_eq!([result[4], o[r][4]], [signed; 2]);
            for grp in [
                0,
                1 + (2 * x + c) as usize,
                5 + c as usize,
                7 + z[2] as usize,
                9 + resource as usize,
            ] {
                let cell = &mut sums[grp][arm as usize];
                for (total, val) in cell.iter_mut().zip([
                    1, o[r][1], result[1], o[r][2], result[2], o[r][3], bouts, signed,
                ]) {
                    *total += i64::from(val);
                }
            }
        }
        let received = e[1] > 0 && e[1] < b + 48;
        let cs = summary.costs.entry([x, c, arm, w]).or_default();
        for (sum, val) in cs.iter_mut().zip([
            1,
            (initial >= 0) as i32,
            z[22],
            z[21],
            z[23],
            z[24],
            z[25],
            z[26],
            z[27],
            e[9],
            e[10],
            e[11],
            e[12],
            received as i32,
            if received { e[1] - b } else { 0 },
            (e[1] > 0) as i32,
            (e[3] + e[4] == 1) as i32,
            e[5],
            e[6],
            result[2],
            (!dead) as i32,
            bouts,
            (cause == 1) as i32,
            (cause == 2) as i32,
            z[15],
        ]) {
            *sum += i64::from(val);
        }
    }
    assert_eq!(cells, [64; 4]);
    let mut slots = vec![0; LEN];
    let mut accepted = vec![0; LEN];
    rows(path("offers"), |_, r| {
        let id = n(r[0]);
        let z = l[id];
        let arm = z[8] as usize;
        let off = int(r[1]);
        let offsets: &[i32] = if arm == 3 {
            &[0, 6, 9, 12, 18, 24, 27, 30, 36]
        } else {
            &SLOTS[arm]
        };
        assert_eq!(off, offsets[slots[id]]);
        slots[id] += 1;
        let status = int(r[2]);
        let before = int(r[3]);
        let tokens = int(r[4]);
        let obs = int(r[9]);
        assert_eq!(status == 0, z[16] != 0 && z[13] < z[4] + off);
        if status > 0 {
            assert!(before > 0);
            let p = int(r[5]);
            let marker = int(r[7]);
            let redirect = status == 3;
            assert_eq!(status == 1, tokens == 0);
            assert_eq!(marker, p ^ i32::from(redirect));
            if !redirect {
                assert_eq!(r[6], r[8]);
            } else {
                accepted[id] += 1;
            }
            let rank = int(r[16]);
            let alt = int(r[20]);
            let new = int(r[21]);
            let prev = int(r[18]);
            let bit = if z[7] == 0 {
                int(r[14]) >= 8
            } else {
                window(rank, alt) == 0
            };
            assert_eq!(bit, int(r[11]) == 1);
            if p == z[2] {
                assert_eq!(alt, new);
            }
            let at = z[4] + off;
            assert_eq!(
                obs,
                if z[16] != 0 && z[13] == at {
                    if z[16] == 1 { 0 } else { 1 }
                } else {
                    2
                }
            );
            *summary
                .memory
                .entry([
                    z[7],
                    z[8],
                    z[9],
                    off,
                    window(rank, prev),
                    window(rank, alt),
                    window(rank, new),
                    int(r[13]),
                ])
                .or_default() += 1;
        }
        *summary
            .slots
            .entry([z[7], z[8], z[9], off, status, obs])
            .or_default() += 1;
    })?;
    for (id, z) in l.iter().enumerate() {
        let arm = z[8];
        assert_eq!(slots[id], if arm == 3 { 9 } else { 5 });
        if arm != 3 {
            assert_eq!(accepted[id], z[22]);
        }
    }
    check_traces(path("trace"), &l, &a, &v, sample)?;
    check_assignment_contrasts(&o, &sums[0]);
    Ok(sums)
}
// Recover physical feedback, finished bouts and reserve on every sampled continuation.
fn check_traces(
    path: PathBuf,
    life: &[[i32; 29]],
    assays: &[V],
    visits: &[[i32; 13]],
    sample: [Option<i32>; 2],
) -> Result {
    let roots = [sample[0].unwrap(), sample[1].unwrap()];
    let mut seen = vec![[0i32; 7]; LEN];
    let mut acquisition = [0; 2];
    let mut prefix = std::collections::HashMap::new();
    rows(path, |_, r| {
        let root = int(r[0]);
        let sample_index = roots.iter().position(|v| *v == root).unwrap();
        let tag = r[2];
        let t = int(r[3]);
        if tag == "A" {
            acquisition[sample_index] += 1;
            assert_eq!(t, acquisition[sample_index]);
            return;
        }
        let k = n(r[1]);
        let after = int(r[6]);
        if tag.starts_with("prefix") {
            let h = usize::from(tag == "prefixH");
            let v = prefix
                .entry((root, k, h))
                .or_insert((0, if k >= 2 { 192 } else { 64 }, 64));
            assert_eq!((t, int(r[5])), (v.0 + 1, v.1));
            *v = (t, after, v.2 - i32::from(r[7] != r[9]));
            return;
        }
        let mut parts = tag.split('-').map(n);
        let (x, c, arm) = (
            parts.next().unwrap(),
            parts.next().unwrap(),
            parts.next().unwrap(),
        );
        let id =
            (root - life[0][1]) as usize * 128 + (k % 4) * 32 + x * 16 + c * 8 + arm * 2 + k / 4;
        let z = life[id];
        let s = &mut seen[id];
        assert_eq!(t, z[4] + s[0]);
        assert_eq!(int(r[5]), if s[0] == 0 { z[10] } else { s[1] });
        s[0] += 1;
        s[1] = after;
        let red = r[7] != r[9];
        s[2] += i32::from(red);
        if int(r[11]) != 2 && int(r[9]) != z[2] {
            if s[3] == 0 {
                s[3] = t;
            }
            s[4 + usize::from(red)] += 1;
            s[6] += i32::from(t < z[4] + 48);
        }
    })?;
    assert_eq!(acquisition, [512; 2]);
    for (id, z) in life
        .iter()
        .enumerate()
        .filter(|(_, z)| roots.contains(&z[1]))
    {
        let s = seen[id];
        let start = prefix
            .get(&(z[1], z[5] as usize, z[6] as usize))
            .copied()
            .unwrap_or((0, if z[5] >= 2 { 192 } else { 64 }, 64));
        assert_eq!(start, (z[12], z[10], z[11]));
        assert_eq!(s[0] + z[12], z[13]);
        assert_eq!(z[11] - s[2], z[15]);
        assert_eq!(if s[0] == 0 { z[10] } else { s[1] }, z[14]);
        assert_eq!(
            [s[3], s[4], s[5]],
            [visits[id][1], visits[id][3], visits[id][4]]
        );
        assert_eq!(s[6], assays[id * 6 + 3][5] + assays[id * 6 + 3][6]);
    }
    Ok(())
}

// Form both contrasts on each matched set before summing. Twice the
// regularity contrast preserves exact integer arithmetic for its mixture.
fn check_assignment_contrasts(rows: &[[i32; 5]], pooled: &[[i64; 8]; 4]) {
    let mut direct = [[0i64; 8]; 2];
    for set in rows.chunks_exact(8) {
        let mut arm = [[0; 8]; 3];
        for (a, pair) in arm.iter_mut().zip(set.chunks_exact(2)) {
            let r = pair[0];
            let s = pair[1];
            *a = [r[1] - s[1], r[1], s[1], r[1] + s[1], r[2], s[2], r[3], s[3]];
        }
        for j in 0..8 {
            direct[0][j] += i64::from(2 * arm[0][j] - arm[1][j] - arm[2][j]);
            direct[1][j] += i64::from(arm[1][j] - arm[2][j]);
        }
    }
    let levels = pooled.map(|a| [a[1] - a[2], a[1], a[2], a[1] + a[2], a[3], a[4], a[5], a[6]]);
    for j in 0..8 {
        assert_eq!(direct[0][j], 2 * levels[0][j] - levels[1][j] - levels[2][j]);
        assert_eq!(direct[1][j], levels[1][j] - levels[2][j]);
    }
    for row in direct {
        assert_eq!(row[0], row[1] - row[2]);
        assert_eq!(row[3], row[1] + row[2]);
    }
}
