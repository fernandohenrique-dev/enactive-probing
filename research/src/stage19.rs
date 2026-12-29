//! Stage 19 reads archived records only. All contrasts are exploratory.
use super::*;
use std::collections::{BTreeMap, HashSet};
pub(crate) mod accounting;
mod evidence;
pub(crate) mod inference;
pub(crate) mod review;
const COMPARISONS: [(usize, usize); 4] = [(0, 1), (0, 2), (0, 3), (2, 3)];
const ARCHIVE: &str = "experiments/18-policy-handoff";
type Counts = BTreeMap<String, i64>;
type Groups = BTreeMap<String, Vec<i64>>;
fn increment(map: &mut Counts, key: String, n: i64) {
    *map.entry(key).or_default() += n
}
fn sum_group(map: &mut Groups, key: String, values: &[i64]) {
    let row = map.entry(key).or_insert_with(|| vec![0; values.len()]);
    for (v, n) in row.iter_mut().zip(values) {
        *v += n;
    }
}
fn csv(path: &Path, head: &str) -> Result<BufWriter<File>> {
    let mut f = output(path)?;
    writeln!(f, "{head}")?;
    Ok(f)
}
fn table(path: &Path, key: &str, map: &Groups, columns: &str) -> Result {
    let mut f = csv(path, &format!("{key},{columns}"))?;
    for (k, values) in map {
        write!(f, "{k}")?;
        for v in values {
            write!(f, ",{v}")?;
        }
        writeln!(f)?;
    }
    f.flush()?;
    Ok(())
}
#[derive(Default, Clone, Copy)]
struct WorldRow {
    boundary: usize,
    old: usize,
    polarity: usize,
    start: i32,
    tokens: i32,
    bouts: i32,
    death: i32,
    end_energy: i32,
    prefer: [i32; 5],
    check: u8,
    end: i32,
    first: i32,
    redirects: i32,
    feedback: i32,
    charged: i32,
    visits: [i32; 7],
    flags: u8,
    disagree: i32,
}
impl WorldRow {
    fn status(self) -> usize {
        if self.start == 0 {
            0
        } else if self.prefer[0] == 16 {
            1
        } else if self.prefer[0] > 16 {
            2
        } else if self.end == 0 {
            3
        } else if self.visits[0] + self.visits[1] == 0 {
            4
        } else {
            match self.prefer[2].cmp(&16) {
                std::cmp::Ordering::Less => 5,
                std::cmp::Ordering::Equal => 6,
                _ => 7,
            }
        }
    }
    fn latency(self) -> usize {
        if self.first > 0 {
            usize::from(self.first >= self.boundary as i32 + 12)
        } else if self.end > 0 {
            2
        } else {
            3
        }
    }
    fn metrics(self) -> [i64; 22] {
        let eligible = (0..16).contains(&self.prefer[0]);
        let live = self.end > 0;
        [
            1,
            self.start as i64,
            self.tokens as i64,
            i64::from(self.start > 0),
            i64::from(eligible),
            i64::from(self.prefer[0].max(0)),
            self.visits[2] as i64,
            self.visits[3] as i64,
            self.visits[0] as i64,
            self.visits[1] as i64,
            self.redirects as i64,
            self.charged as i64,
            self.end as i64,
            (self.tokens - self.redirects) as i64,
            i64::from(live),
            self.bouts as i64,
            (self.first - self.boundary as i32).max(0) as i64,
            i64::from(self.first > 0),
            i64::from(self.latency() == 0),
            i64::from(self.latency() == 1),
            i64::from(self.latency() == 2),
            i64::from(self.latency() == 3),
        ]
    }
}
const ENCOUNTERS: &str = "n,start_energy,start_tokens,start_alive,initial_old,initial_new_choices_if_alive,ordinary_feedback,redirect_feedback,new_ordinary,new_redirected,redirect_attempts,charges,end_energy,remaining_tokens,alive48,lifetime,latency_sum,completed_new,first_0_11,first_12_47,no_visit_alive,no_visit_dead";
type Panel = Vec<WorldRow>;
fn index(i: usize, root: usize, k: usize, x: usize, a: usize) -> usize {
    let r = root.checked_sub(640000 + i * 256).unwrap();
    assert!(r < 256 && k < 8 && x < 2 && a < 4);
    ((r * 8 + k) * 2 + x) * 4 + a
}
fn score(pair: [WorldRow; 2]) -> i32 {
    let [r, s] = pair;
    if !(0..16).contains(&r.prefer[0]) || r.end == 0 || s.end == 0 {
        return 0;
    }
    i32::from(r.first > 0 && r.prefer[2] > 16 && s.prefer[2] < 16)
        - i32::from(s.first > 0 && s.prefer[2] > 16 && r.prefer[2] < 16)
}
fn pattern(p: [WorldRow; 2]) -> usize {
    usize::from(p[0].status() == 7) + 2 * usize::from(p[1].status() == 7)
}
fn gain(p: usize) -> i32 {
    (p & 1) as i32 - (p >> 1) as i32
}
// The twin can prevent a world-specific event from earning a signed point.
fn residual(p: [WorldRow; 2]) -> (i32, &'static str) {
    let state = pattern(p);
    if state == 0 || state == 3 {
        return (0, "balanced events");
    }
    let twin = p[usize::from(state == 1)];
    let reason = if twin.end == 0 {
        "opposite dead"
    } else if twin.prefer[2] == 16 {
        "opposite tie"
    } else if twin.prefer[2] > 16 {
        "opposite strict new without qualifying visit"
    } else {
        return (0, "opposite strict old");
    };
    (gain(state), reason)
}
fn load_panel(dir: &Path, i: usize) -> Result<Panel> {
    let mut data = vec![WorldRow::default(); 256 * 8 * 2 * 4];
    let shard = |name| dir.join("data").join(format!("{i:03}-{name}.csv.gz"));
    rows(shard("lives"), |_, r| {
        let a = n(r[6]);
        if a >= 4 {
            return;
        }
        let v = &mut data[index(i, n(r[0]), n(r[4]), n(r[5]), a)];
        assert_eq!(v.flags, 0);
        v.flags = 1;
        v.boundary = n(r[3]);
        v.old = n(r[1]);
        v.polarity = n(r[2]);
        v.start = int(r[7]);
        v.tokens = int(r[8]);
        v.bouts = int(r[9]);
        v.end_energy = int(r[10]);
        v.death = int(r[11]);
        assert!((1..=256).contains(&v.boundary) && v.old < 2 && v.polarity < 2);
    })?;
    rows(shard("assays"), |_, r| {
        let a = n(r[3]);
        if a >= 4 {
            return;
        }
        let v = &mut data[index(i, n(r[0]), n(r[1]), n(r[2]), a)];
        let t = n(r[4]);
        let j = [
            v.boundary,
            v.boundary + 12,
            v.boundary + 48,
            v.boundary + 256,
            4097,
        ]
        .iter()
        .position(|b| *b == t)
        .unwrap();
        let bit = 1 << j;
        assert_eq!(v.check & bit, 0);
        v.check |= bit;
        v.prefer[j] = int(r[5]);
        let energy = int(r[7]);
        assert_eq!(v.prefer[j] == -1, energy == 0);
        assert_eq!(energy > 0, v.death == 0 || v.bouts >= t as i32);
        if j == 0 {
            assert_eq!(v.start, energy)
        }
        if j == 2 {
            v.end = energy;
            v.first = int(r[6]);
            v.redirects = int(r[8]);
            v.feedback = int(r[9]);
            v.charged = int(r[11]);
        }
    })?;
    rows(dir.join(format!("visits/{i:03}-visits.csv")), |_, r| {
        let a = n(r[3]);
        if a >= 4 {
            return;
        }
        let v = &mut data[index(i, n(r[0]), n(r[1]), n(r[2]), a)];
        assert_eq!(v.flags, 1);
        v.flags |= 2;
        v.visits = std::array::from_fn(|j| int(r[4 + j]));
        let [on, rn, o, rr, correct, alive, _] = v.visits;
        assert!(on <= o && rn <= rr && correct <= rr);
        assert_eq!(v.feedback, o + rr);
        assert_eq!(v.end > 0, alive == 1);
        assert_eq!(v.first > 0, on + rn > 0);
        if v.first > 0 {
            assert!((v.boundary..v.boundary + 48).contains(&(v.first as usize)));
        }
        let attempts = (v.bouts - v.boundary as i32 + 1).clamp(0, 48);
        let fatal = attempts > 0 && v.death == 1 && v.bouts < (v.boundary + 48) as i32;
        assert_eq!(v.feedback, attempts - i32::from(fatal));
        assert!((rr..=rr + i32::from(fatal)).contains(&v.redirects) && v.redirects <= v.tokens);
        let max = 2 * attempts + 4 * (n(r[1]) % 2) as i32 * v.redirects;
        if fatal {
            assert!((0..=5).contains(&(max - v.charged)));
        } else {
            assert_eq!(v.charged, max);
        }
    })?;
    rows(shard("first"), |_, r| {
        let a = n(r[3]);
        if a > 3 {
            return;
        }
        assert!(a > 0);
        let v = &mut data[index(i, n(r[0]), n(r[1]), n(r[2]), a)];
        assert_eq!(v.disagree, 0);
        v.disagree = int(r[4]);
        assert!((v.boundary..v.boundary + 48).contains(&(v.disagree as usize)));
    })?;
    assert!(data.iter().all(|v| v.flags == 3 && v.check == 31));
    Ok(data)
}

fn inventory(src: &Path, out: &Path) -> Result {
    let manifest = fs::read_to_string(Path::new(ARCHIVE).join("data-SHA256SUMS"))?;
    assert_eq!(manifest, fs::read_to_string(src.join("data/SHA256SUMS"))?);
    let mut inv = csv(&out.join("inventory.csv"), "input,bytes,sha256")?;
    let mut seen = HashSet::new();
    for line in manifest.lines() {
        let (h, name) = line.split_once("  ").unwrap();
        assert!(seen.insert(name));
        let p = src.join("data").join(name);
        let hash = digest(File::open(&p)?)?;
        assert_eq!(hash, h);
        writeln!(inv, "data/{name},{},{hash}", p.metadata()?.len())?;
    }
    for i in 0..128 {
        for f in [
            "assays", "behavior", "first", "late", "lives", "tables", "trace", "training",
        ] {
            assert!(seen.contains(format!("{i:03}-{f}.csv.gz").as_str()));
        }
        let name = format!("visits/{i:03}-visits.csv");
        let p = src.join(&name);
        writeln!(
            inv,
            "{name},{},{}",
            p.metadata()?.len(),
            digest(File::open(p)?)?
        )?;
    }
    assert_eq!(seen.len(), 1024);
    inv.flush()?;
    let regenerated = out.join("verified-visits");
    handoff_archive::visits(&src.join("visits"), &regenerated)?;
    for name in ["visit-intervals.csv", "visit-panels.csv", "draw-check.txt"] {
        let published = if name == "visit-panels.csv" {
            "visit-panels.csv.gz"
        } else {
            name
        };
        assert_eq!(
            digest(File::open(regenerated.join(name))?)?,
            digest(input(&Path::new(ARCHIVE).join(published))?)?
        );
    }
    Ok(())
}
pub fn run(src: &Path, out: &Path) -> Result {
    fs::create_dir(out)?;
    inventory(src, out)?;
    eprintln!("Inventory and published visit summaries verified.");
    let mut audit = csv(
        &out.join("verification.txt"),
        "Stage 19 exploratory archive checks",
    )?;
    let mut groups = Groups::new();
    let mut statuses = Counts::new();
    let mut discrepancies = Counts::new();
    let mut margins = Counts::new();
    let mut buckets = Counts::new();
    let mut paired = Groups::new();
    let mut controls = Groups::new();
    let mut first_groups = Groups::new();
    let mut ledger = flate2::write::GzEncoder::new(
        output(&out.join("assignment-ledger.csv.gz"))?,
        flate2::Compression::fast(),
    );
    writeln!(
        ledger,
        "panel,root,setting,prefix,arm,world,old,polarity,boundary,status,initial_preference,final_preference,first_new,start_energy,start_tokens,end_energy,end_tokens,death_type_lifetime,bouts,charged,ordinary_feedback,redirect_feedback,new_ordinary,new_redirect,registered_score,event_pattern,D_minus_score,first_disagreement_vs_original"
    )?;
    let mut panels = Vec::new();
    let mut panel_cells = Vec::new();
    let mut trace_counts = [0u64; 7];
    for i in 0..128 {
        let data = load_panel(src, i)?;
        evidence::check(src, i, &data, &mut trace_counts)?;
        let mut totals = inference::Totals::default();
        let mut cells = Counts::new();
        let mut physical = [0; 4];
        for root in 640000 + i * 256..640000 + (i + 1) * 256 {
            for k in 0..4 {
                for x in 0..2 {
                    let get = |a: usize| {
                        [
                            data[index(i, root, k, x, a)],
                            data[index(i, root, k + 4, x, a)],
                        ]
                    };
                    let base = get(0)[0];
                    if k == 0 && x == 0 {
                        physical[base.old * 2 + base.polarity] += 1;
                    }
                    for a in 0..4 {
                        let p = get(a);
                        let pat = pattern(p);
                        let signed = score(p);
                        let (diff, reason) = residual(p);
                        assert_eq!(gain(pat) - signed, diff);
                        increment(
                            &mut discrepancies,
                            format!("{x},{a},{pat},{signed},{diff},{reason}"),
                            1,
                        );
                        totals.add(base.old, x, a, pat, signed);
                        for (w, v) in p.into_iter().enumerate() {
                            assert_eq!(
                                (
                                    v.old,
                                    v.polarity,
                                    v.boundary,
                                    v.start,
                                    v.tokens,
                                    v.prefer[0]
                                ),
                                (
                                    base.old,
                                    base.polarity,
                                    base.boundary,
                                    base.start,
                                    base.tokens,
                                    base.prefer[0]
                                )
                            );
                            let d = if a == 0 { -1 } else { v.disagree };
                            writeln!(
                                ledger,
                                "{i},{root},{k},{x},{a},{w},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{signed},{pat},{diff},{d}",
                                v.old,
                                v.polarity,
                                v.boundary,
                                v.status(),
                                v.prefer[0],
                                v.prefer[2],
                                v.first,
                                v.start,
                                v.tokens,
                                v.end,
                                v.tokens - v.redirects,
                                v.death,
                                v.bouts,
                                v.charged,
                                v.visits[2],
                                v.visits[3],
                                v.visits[0],
                                v.visits[1]
                            )?;
                        }
                    }
                    for &(l, r) in &COMPARISONS {
                        let (before, after) = (get(l), get(r));
                        let (p, q) = (pattern(before), pattern(after));
                        let (s, t) = (score(before), score(after));
                        for (family, pool) in [(x, false), (2, true)] {
                            let key = format!("{family},{l},{r}");
                            increment(&mut cells, format!("switch,{key},{p},{q}"), 1);
                            increment(&mut cells, format!("score,{key},{s},{t}"), 1);
                            increment(
                                &mut statuses,
                                format!(
                                    "{key},{},{},{},{}",
                                    before[0].status(),
                                    before[1].status(),
                                    after[0].status(),
                                    after[1].status()
                                ),
                                1,
                            );
                            for (a, event, sc) in [(l, p, s), (r, q, t)] {
                                increment(&mut margins, format!("switch,{key},{a},{event}"), 1);
                                increment(&mut margins, format!("score,{key},{a},{sc}"), 1);
                            }
                            if pool {
                                continue;
                            }
                            let same = std::array::from_fn::<_, 2, _>(|w| {
                                before[w].visits[..2] == after[w].visits[..2]
                            });
                            let shared = i64::from(same == [true, true]);
                            let energy = [32, 64, 128].partition_point(|&z| base.start > z);
                            let token =
                                usize::from(base.tokens > 0) + usize::from(base.tokens > 16);
                            sum_group(
                                &mut controls,
                                format!("{x},{l},{r},{energy},{token},{k}"),
                                &[
                                    1,
                                    i64::from(gain(q) - gain(p)),
                                    i64::from((q & 1) as i32 - (p & 1) as i32),
                                    i64::from((q >> 1) as i32 - (p >> 1) as i32),
                                ],
                            );
                            for w in 0..2 {
                                let eligible = i64::from((0..16).contains(&base.prefer[0]));
                                let same_world = i64::from(same[w]);
                                let changes = i64::from((q >> w & 1) as i32 - (p >> w & 1) as i32);
                                sum_group(
                                    &mut paired,
                                    format!("{x},{l},{r},{w},{shared},{same_world}"),
                                    &[
                                        1,
                                        eligible,
                                        i64::from(before[w].end > 0),
                                        i64::from(after[w].end > 0),
                                        i64::from(before[w].end > 0 && after[w].end > 0),
                                        changes,
                                        i64::from(gain(q) - gain(p)),
                                    ],
                                );
                                for (a, world) in [(l, before[w]), (r, after[w])] {
                                    sum_group(
                                        &mut groups,
                                        format!("{key},{p},{q},{w},{a}"),
                                        &world.metrics(),
                                    );
                                }
                                if l == 0 {
                                    let v = after[w];
                                    let orig = before[w];
                                    let bucket = if v.disagree > 0 {
                                        usize::from(v.disagree - v.boundary as i32 >= 12)
                                    } else if orig.end > 0 {
                                        2
                                    } else {
                                        3
                                    };
                                    if v.disagree == 0 {
                                        assert_eq!(
                                            (orig.end, orig.first, orig.prefer[2]),
                                            (v.end, v.first, v.prefer[2])
                                        );
                                    }
                                    sum_group(
                                        &mut first_groups,
                                        format!("{x},{r},{w},{bucket}"),
                                        &[1, i64::from(t - s)],
                                    );
                                    increment(
                                        &mut buckets,
                                        format!("{i},{x},{r},{w},{bucket}"),
                                        i64::from(t - s),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(physical, [64; 4]);
        panels.push(totals);
        panel_cells.push(cells);
        eprintln!("Checked panel {i}");
    }
    ledger.finish()?.flush()?;
    table(
        &out.join("encounters.csv"),
        "prefix,from_arm,to_arm,from_pattern,to_pattern,world,arm",
        &groups,
        ENCOUNTERS,
    )?;
    table(
        &out.join("equal-exposure.csv"),
        "prefix,from_arm,to_arm,world,both_worlds_equal,world_equal",
        &paired,
        "n,eligible,alive_original,alive_replacement,both_alive,world_switch_change_count,D_change_count",
    )?;
    table(
        &out.join("baseline-resources.csv"),
        "prefix,from_arm,to_arm,reserve_bin,token_bin,setting",
        &controls,
        "n,D_change_count,R_change_count,S_change_count",
    )?;
    table(
        &out.join("first-disagreement.csv"),
        "prefix,arm_vs_original,world,bucket",
        &first_groups,
        "n,paired_score_change_count",
    )?;
    for (name, heading, map) in [
        (
            "status-transitions",
            "prefix,from_arm,to_arm,from_rev,from_sham,to_rev,to_sham",
            statuses,
        ),
        (
            "score-reconciliation",
            "prefix,arm,switch_pattern,signed_score,D_minus_score,reason",
            discrepancies,
        ),
    ] {
        let mut f = csv(&out.join(format!("{name}.csv")), &format!("{heading},n"))?;
        for (k, v) in map {
            writeln!(f, "{k},{v}")?;
        }
        f.flush()?;
    }
    inference::finish(out, &panels, &panel_cells, &margins, &buckets)?;
    writeln!(
        audit,
        "128 panels; 1024 archived shards verified against the versioned manifest; 128 existing visit ledgers hashed and all published visit summaries reproduced.\nTrace audit [rows, comparisons, ordered identical, counts identical, counts differing, unavailable, incomplete] = {trace_counts:?}\nArithmetic, margins, prior panel numerators, feasibility counts, historical intervals and draw digest verified.\nPost-handoff first disagreement for arm 3 versus 2 is unavailable. Frozen per-scene assay choices are unavailable."
    )?;
    audit.flush()?;
    Ok(())
}
