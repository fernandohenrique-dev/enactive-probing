//! Conditional and assigned descriptive rates. Reuse the same panel draws.
use super::*;
use std::collections::BTreeMap;
type Series = BTreeMap<(usize, usize, &'static str), Vec<[i64; 2]>>;
pub(super) fn run(dir: &Path, out: &Path) -> Result {
    fs::create_dir(out)?;
    let mut series = Series::new();
    let mut windows = BTreeMap::<[i32; 8], i64>::new();
    let mut gaps = BTreeMap::<[i32; 5], i64>::new();
    let mut visits_by_slot = BTreeMap::<[i32; 7], i64>::new();
    for i in 0..128 {
        let path = |name: &str| dir.join(format!("{i:03}-{name}.csv.gz"));
        let mut life = Vec::with_capacity(32768);
        rows(path("life"), |_, r| {
            life.push(std::array::from_fn::<_, 29, _>(|j| int(r[j])))
        })?;
        let mut add = |a: usize, w: usize, key: &'static str, num: i32, den: i32| {
            let v = series
                .entry((a, w, key))
                .or_insert_with(|| vec![[0; 2]; 128]);
            v[i][0] += i64::from(num);
            v[i][1] += i64::from(den);
        };
        rows(path("visits"), |id, r| {
            let z = life[id];
            let (arm, w) = (z[8] as usize, z[9] as usize);
            let first = int(r[1]);
            let bouts = (z[13] - z[12]).min(48);
            let feedback = z[26] + z[27];
            let new = int(r[9]) + int(r[10]);
            let received = (new > 0) as i32;
            let gapcount = int(r[5]);
            for (label, num, den) in [
                ("window_attempts_per_assigned", bouts, 1),
                ("window_completed_per_attempt", feedback, bouts),
                ("window_redirect_feedback_per_redirect", z[27], z[22]),
                (
                    "window_ordinary_feedback_per_ordinary_attempt",
                    z[26],
                    bouts - z[22],
                ),
                ("any_new_feedback_48_per_assigned", received, 1),
                (
                    "first_new_offset_given_observed_48",
                    if received > 0 { first - z[4] } else { 0 },
                    received,
                ),
                ("completed_ordinary_new_per_assigned", int(r[9]), 1),
                ("completed_redirect_new_per_assigned", int(r[10]), 1),
                (
                    "mean_intervisit_gap_given_completed_gap",
                    int(r[6]),
                    gapcount,
                ),
                ("window_cost_per_assigned", z[23] + z[24], 1),
                ("accepted_per_assigned", z[22], 1),
                ("end_alive_per_assigned", (z[16] == 0) as i32, 1),
            ] {
                add(arm, w, label, num, den);
            }
            if arm == 3 {
                let available = bouts - int(r[12]);
                add(arm, w, "available_per_planned", available, 48);
                add(arm, w, "accepted_per_available", z[22], available);
            }
            let n = int(r[3]) + int(r[4]);
            let support = n.min(2);
            let terminal = if z[10] == 0 { 3 } else { z[16] };
            *gaps
                .entry([z[7], z[8], z[9], support, terminal])
                .or_default() += 1;
        })?;
        let mut prev = vec![[[-1i32; 3]; 3]; 32768];
        rows(path("offers"), |_, r| {
            let z = life[n(r[0])];
            let arm = z[8] as usize;
            let w = z[9] as usize;
            let off = int(r[1]);
            let status = int(r[2]);
            let obs = int(r[9]);
            let av = (status >= 2) as i32;
            let accepted = (status == 3) as i32;
            if arm < 3 {
                add(arm, w, "available_per_planned", av, 1);
                add(arm, w, "accepted_per_available", accepted, av);
            }
            // Unrestricted observations at offsets shared between masks enter separate reference slices.
            for (template, slots) in [[0, 9, 18, 27, 36], [0, 6, 18, 30, 36], [0, 12, 18, 24, 36]]
                .iter()
                .enumerate()
            {
                if (arm == template || arm == 3) && slots.contains(&off) {
                    let marker = if status == 0 {
                        -1
                    } else {
                        i32::from(int(r[7]) != z[2])
                    };
                    *visits_by_slot
                        .entry([z[8], template as i32, z[9], off, status, marker, obs])
                        .or_default() += 1;
                    if status == 0 {
                        continue;
                    }
                    let rank = int(r[16]);
                    let previous = &mut prev[n(r[0])][template];
                    let prev_marker = previous[2];
                    let intervening = if previous[0] < 0 {
                        -1
                    } else {
                        rank - previous[0]
                    };
                    let age = if previous[1] < 0 {
                        -1
                    } else {
                        rank - previous[1] + 1
                    };
                    *windows
                        .entry([
                            z[7],
                            z[8],
                            template as i32,
                            z[9],
                            off,
                            intervening,
                            age,
                            prev_marker,
                        ])
                        .or_default() += 1;
                    *previous = [rank, if obs > 0 { rank + 1 } else { -1 }, int(r[7])];
                }
            }
        })?;
    }
    fn sparse<const N: usize>(
        out: &Path,
        name: &str,
        header: &str,
        map: BTreeMap<[i32; N], i64>,
    ) -> Result {
        let mut f = output(&out.join(name))?;
        writeln!(f, "{header},cases")?;
        for (k, v) in map {
            for val in k {
                write!(f, "{val},")?;
            }
            writeln!(f, "{v}")?;
        }
        f.flush()?;
        Ok(())
    }
    sparse(
        out,
        "previous-offer.csv",
        "controller,schedule,template,world,offset,observations_since_previous_lookup,previous_feedback_age,previous_marker",
        windows,
    )?;
    sparse(
        out,
        "visit-support.csv",
        "controller,schedule,world,completed_new_0_1_2plus,end_reason",
        gaps,
    )?;
    sparse(
        out,
        "delivered-at-slots.csv",
        "schedule,template,world,offset,status,physical_new,observation",
        visits_by_slot,
    )?;
    let mut pcg = stats::Pcg::new(202016);
    let indices: Vec<u8> = (0..12_800_000).map(|_| pcg.index(7) as u8).collect();
    let mut f = output(&out.join("encounter-rates.csv"))?;
    writeln!(
        f,
        "schedule,world,measure,numerator,denominator,estimate,lo95,hi95,undefined_draws"
    )?;
    for ((a, w, label), v) in series {
        let mut dist = Vec::with_capacity(100000);
        for draw in indices.chunks_exact(128) {
            let [mut num, mut den] = [0i64; 2];
            for &j in draw {
                num += v[j as usize][0];
                den += v[j as usize][1];
            }
            if den > 0 {
                dist.push(num as f64 / den as f64);
            }
        }
        let (num, den) = (
            v.iter().map(|p| p[0]).sum::<i64>(),
            v.iter().map(|p| p[1]).sum::<i64>(),
        );
        let missing = 100000 - dist.len();
        let bounds = if dist.len() > 1 {
            stats::bounds(dist)
        } else {
            [f64::NAN; 2]
        };
        writeln!(
            f,
            "{a},{w},{label},{num},{den},{:.8},{:.8},{:.8},{missing}",
            num as f64 / den as f64,
            bounds[0],
            bounds[1]
        )?;
    }
    f.flush()?;
    Ok(())
}
