use super::*;
// PCG XSL RR 128/64 with the four-word SeedSequence initialization used
// for the archived draws. Bounded draws here have power-of-two bounds.
pub struct Pcg {
    state: u128,
    inc: u128,
    cached: Option<u32>,
}
impl Pcg {
    pub fn new(seed: u32) -> Self {
        fn hash(x: u32, k: &mut u32, m: u32) -> u32 {
            let x = x ^ *k;
            *k = k.wrapping_mul(m);
            let x = x.wrapping_mul(*k);
            x ^ (x >> 16)
        }
        let mut k = 0x43b0d7e5;
        let mut pool = [seed, 0, 0, 0].map(|x| hash(x, &mut k, 0x931e8875));
        for i in 0..4 {
            for j in 0..4 {
                if i != j {
                    let x = 0xca01f9ddu32.wrapping_mul(pool[j]).wrapping_sub(
                        0x4973f715u32.wrapping_mul(hash(pool[i], &mut k, 0x931e8875)),
                    );
                    pool[j] = x ^ (x >> 16);
                }
            }
        }
        k = 0x8b51f9dd;
        let a: [u128; 8] = std::array::from_fn(|i| hash(pool[i % 4], &mut k, 0x58f38ded) as u128);
        let wide = |i: usize| (a[i] << 64) | (a[i + 1] << 96) | a[i + 2] | (a[i + 3] << 32);
        let inc = (wide(4) << 1) | 1;
        let mut rng = Self {
            state: inc.wrapping_add(wide(0)),
            inc,
            cached: None,
        };
        rng.step();
        rng
    }
    fn step(&mut self) -> u64 {
        self.state = self
            .state
            .wrapping_mul(0x2360ed051fc65da44385df649fccf645)
            .wrapping_add(self.inc);
        ((self.state >> 64) as u64 ^ self.state as u64).rotate_right((self.state >> 122) as u32)
    }
    pub fn index(&mut self, bits: u32) -> usize {
        let word = self.cached.take().unwrap_or_else(|| {
            let x = self.step();
            self.cached = Some((x >> 32) as u32);
            x as u32
        });
        (word >> (32 - bits)) as usize
    }
}
pub fn bounds(mut x: Vec<f64>) -> [f64; 2] {
    if x.iter().any(|v| !v.is_finite()) {
        return [f64::NAN; 2];
    }
    x.sort_unstable_by(f64::total_cmp);
    [0.025, 0.975].map(|p| {
        let r = p * (x.len() - 1) as f64;
        let i = r as usize;
        x[i] + (x[i + 1] - x[i]) * r.fract()
    })
}
pub struct Draws(Vec<[u8; 128]>);
impl Draws {
    pub fn new(stage: usize) -> Self {
        let mut rng = Pcg::new((stage * 10000 + 2016) as u32);
        Self(
            (0..10000)
                .map(|_| {
                    let mut w = [0; 128];
                    for _ in 0..128 {
                        w[rng.index(7)] += 1;
                    }
                    w
                })
                .collect(),
        )
    }
    pub fn ratio(&self, a: &[f64], b: &[f64]) -> [f64; 3] {
        assert_eq!((a.len(), b.len()), (128, 128));
        let [l, h] = bounds(
            self.0
                .iter()
                .map(|w| {
                    let (mut n, mut d) = (0., 0.);
                    for i in 0..128 {
                        n += w[i] as f64 * a[i];
                        d += w[i] as f64 * b[i];
                    }
                    n / d
                })
                .collect(),
        );
        [a.iter().sum::<f64>() / b.iter().sum::<f64>(), l, h]
    }
    pub fn ci(&self, a: &[f64]) -> [f64; 3] {
        self.ratio(a, &[1.; 128])
    }
}
pub fn compare(got: [f64; 3], want: [f64; 3], label: &str) {
    for (a, b) in got.into_iter().zip(want) {
        assert!(
            (a - b).abs() < 1e-9 || a.is_nan() && b.is_nan(),
            "{label} {got:?} != {want:?}"
        );
    }
}
pub fn check_panels(stage: usize, dir: &Path) -> Result {
    recompute(stage, dir, dir)
}
pub fn recompute(stage: usize, dir: &Path, archive: &Path) -> Result {
    use std::collections::BTreeMap;
    let draws = Draws::new(stage);
    let mut columns = BTreeMap::<String, Vec<f64>>::new();
    let p = dir.join("panels.csv");
    if stage == 17 {
        rows(p, |_, r| {
            let col = columns.entry(r[0].to_owned()).or_default();
            assert_eq!(n(r[1]), col.len());
            col.push(r[2].parse().unwrap());
            columns
                .entry(format!("{} denominator", r[0]))
                .or_default()
                .push(r[3].parse().unwrap());
        })?;
    } else {
        let header = BufReader::new(File::open(&p)?).lines().next().unwrap()?;
        rows(p, |i, r| {
            assert_eq!(n(r[0]), i);
            for (s, v) in header.split(',').zip(r).skip(1) {
                columns
                    .entry(s.to_owned())
                    .or_default()
                    .push(v.parse().unwrap_or(f64::NAN));
            }
        })?;
    }
    let mut checked = 0;
    let mut csv = String::from("measure,estimate,lower,upper\n");
    rows(archive.join("intervals.csv"), |_, r| {
        let name = r[0];
        let want = [1, 2, 3].map(|i| r[i].parse().unwrap_or(f64::NAN));
        let got = if stage == 17 {
            draws.ratio(&columns[name], &columns[&format!("{name} denominator")])
        } else if let Some(a) = columns.get(name) {
            draws.ci(a)
        } else if let Some(num) = columns.get(&format!("{name} sum")) {
            draws.ratio(num, &columns[&format!("{name} n")])
        } else if let Some(num) = columns.get(&format!("{name} numerator")) {
            draws.ratio(num, &columns[&format!("{name} denominator")])
        } else if let Some(num) = columns.get(&format!("{name} disagreements")) {
            draws.ratio(
                &num.iter().map(|x| 100. * x).collect::<Vec<_>>(),
                &columns[&format!("{name} count")],
            )
        } else if stage == 16 {
            let (group, measure) = name.rsplit_once(' ').unwrap();
            let mut result = vec![0.; 10001];
            for suffix in ["", " shuffled"] {
                let factor = match (measure, suffix) {
                    ("balanced", "") | ("expected", " shuffled") | ("advantage", "") => 0.5,
                    ("advantage", _) => -0.5,
                    ("balanced", _) | ("expected", _) => continue,
                    _ => panic!("Unknown panel measure {name}"),
                };
                for class in ["1010", "1100"] {
                    let key = format!("{group} {class}{suffix}");
                    let num = &columns[&format!("{key} sum")];
                    let den = &columns[&format!("{key} n")];
                    result[0] += factor * num.iter().sum::<f64>() / den.iter().sum::<f64>();
                    for (slot, w) in result[1..].iter_mut().zip(&draws.0) {
                        let dot = |v: &[f64]| (0..128).map(|j| v[j] * w[j] as f64).sum::<f64>();
                        *slot += factor * dot(num) / dot(den);
                    }
                }
            }
            let [lo, hi] = bounds(result[1..].to_vec());
            [result[0], lo, hi]
        } else {
            panic!("Missing panel column for {name}")
        };
        compare(got, want, name);
        checked += 1;
        csv.push_str(&format!("{name},{},{},{}\n", got[0], got[1], got[2]));
    })?;
    if archive != dir {
        fs::write(dir.join("intervals.csv"), csv)?;
    }
    println!("Stage {stage} paired intervals checked: {checked}");
    Ok(())
}
#[test]
fn reference_stream() {
    let mut rng = Pcg::new(42);
    assert_eq!(rng.step(), 14276969152011380360);
}
#[test]
fn linear_interpolation() {
    assert_eq!(bounds(vec![40., 0.]), [1., 39.]);
}
