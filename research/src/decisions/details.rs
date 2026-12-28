//! Row-level exports for the reserve and attribution audits.
use super::*;
use flate2::{Compression, write::GzEncoder};
use std::collections::BTreeMap;
type Gzip = GzEncoder<BufWriter<File>>;
type QTable = Vec<[(f64, usize, usize); 144]>;
fn compressed(out: &Path, header: &str) -> Result<Gzip> {
    let mut f = GzEncoder::new(output(out)?, Compression::new(5));
    writeln!(f, "{header}")?;
    Ok(f)
}
#[derive(Default, Clone)]
pub(super) struct Extra {
    pub p: f64,
    pub gains: [Option<f64>; 5],
    pub support: [bool; 4],
    pub mask: u32,
    pub rotate: usize,
    start: i32,
    mid: i32,
    low: i32,
    high: i32,
    movement: i32,
    pay: i32,
    fee: i32,
    spill: i32,
    error: f64,
    ordinary: i32,
    correct: i32,
    control: usize,
}
impl Extra {
    pub fn event(&mut self, j: usize, r: &[&str]) {
        let before = int(r[4]);
        let after = int(r[5]);
        if j == 0 {
            self.start = before;
            self.low = before;
            self.high = before;
        }
        if j == 5 {
            self.mid = after;
        }
        self.low = self.low.min(after);
        self.high = self.high.max(after);
        self.movement += (after - before).abs();
        self.pay += int(r[8]);
        self.fee += int(r[7]);
        self.spill += int(r[9]);
        self.mask |= (n(r[10]) as u32) << j;
        self.control = n(r[17]);
        if r[10] == "0" {
            self.ordinary += 1;
            self.correct += i32::from(r[11] == r[17]);
        }
        let prediction = (int(r[16]) + 1) as f64 / (int(r[15]) + int(r[16]) + 2) as f64;
        self.error += (f64::from(int(r[14]) > 0) - prediction).powi(2) / 12.;
    }
    fn at_site(&self) -> Option<f64> {
        (self.ordinary > 0).then(|| self.correct as f64 / self.ordinary as f64)
    }
}
pub(super) struct Export {
    table: QTable,
    decisions: Gzip,
    effects: Option<Gzip>,
    windows: BTreeMap<String, [f64; 10]>,
}
const MATCHING: &str = "root,context,offset,panel,old,energy,tokens,exposure,budget,code,d,D,net,memory,cap,delta,adjusted,span,movement,first6,last6,error,at_site,action0,gap0,action1,gap1,action2,gap2,p,Primary_gain,support01,support02,support12,Exact tokens_gain,No cap_gain,A→B_gain,B→A_gain";
const DECISIONS: &str = "root,context,offset,reason,energy,tokens,visits,proposed,command,state,d,F,X,M,post_F,post_X,post_M,old,boundary,decision,panel,price,branch,code,exposure,budget,delta,cap,n,total,mask,rotate,p0,p1,p2,a0,gap0,n0_0,n1_0,a1,gap1,n0_1,n1_1,a2,gap2,n0_2,n1_2,sampled,mixed,q,rot,D,I,rate,gain,rotation,net,memory,flip,center,center_support,exact,exact_support,nocap,nocap_support,rot_center,rot_center_support";
fn bit(x: bool) -> &'static str {
    if x { "True" } else { "False" }
}
fn opt(x: Option<f64>) -> String {
    x.map(|x| x.to_string()).unwrap_or_default()
}
impl Export {
    pub fn new(stage: usize, data: &Path, out: &Path) -> Result<Self> {
        let mut table = vec![[(0., 0, 0); 144]; 128];
        rows(data.join("tables.csv.gz"), |_, r| {
            if r[1] == if stage == 15 { "T" } else { "A" } && r[2] == "256" {
                table[n(r[0])][n(r[3])] = (
                    r[5].parse::<f64>().unwrap() - r[4].parse::<f64>().unwrap(),
                    n(r[6]),
                    n(r[7]),
                );
            }
        })?;
        let mut effects = None;
        let decisions = if stage == 15 {
            let mut f = output(&out.join("constructed.csv"))?;
            writeln!(
                f,
                "panel,energy,price,visits,tokens,code,state,gap,redirect"
            )?;
            for (p, q) in table.iter().enumerate() {
                for e in [64, 192] {
                    for fee in [0, 4] {
                        for visits in [0, 8] {
                            for t in [64, 8] {
                                for (code, blocks) in [[2, 1, 0, 1], [1, 1, 1, 1], [0, 1, 2, 1]]
                                    .into_iter()
                                    .enumerate()
                                {
                                    let mut reserve = e;
                                    let mut mid = 0;
                                    for (j, n) in blocks.into_iter().enumerate() {
                                        for step in 1..=6 {
                                            reserve += if step == 3 && n > 0 || step == 5 && n == 2
                                            {
                                                10
                                            } else {
                                                -2
                                            };
                                            assert!((1..256).contains(&reserve));
                                        }
                                        if j == 1 {
                                            mid = reserve;
                                        }
                                    }
                                    assert_eq!(reserve, e);
                                    assert_eq!(reserve - mid, 12 * (code as i32 - 1));
                                    let bin = if e == 64 { 1 } else { 3 };
                                    let state = (((bin * 2 + fee / 4) * 2 + visits / 8) * 3 + code)
                                        * 3
                                        + 1
                                        + usize::from(t > 16);
                                    let gap = q[state].0;
                                    writeln!(
                                        f,
                                        "{p},{e},{fee},{visits},{t},{code},{state},{gap:?},{}",
                                        u8::from(gap > 0.)
                                    )?;
                                }
                            }
                        }
                    }
                }
            }
            f.flush()?;
            compressed(&out.join("matching.csv.gz"), MATCHING)?
        } else {
            let path = files(data, stage, "copies").remove(0);
            let mut header = BufReader::new(input(&path)?).lines().next().unwrap()?;
            header.push_str(",panel,price,old,boundary,life,R_fee,R_action,S_fee,S_action,env0,envW,env1,interaction,complete,pattern");
            effects = Some(compressed(&out.join("effects.csv.gz"), &header)?);
            compressed(&out.join("decisions.csv.gz"), DECISIONS)?
        };
        Ok(Self {
            table,
            decisions,
            effects,
            windows: BTreeMap::new(),
        })
    }
    pub fn shard(
        &mut self,
        stage: usize,
        data: &Path,
        shard: usize,
        a: &[Decision],
        assignment: &[Option<(usize, usize, usize)>],
    ) -> Result {
        let start = base(stage) + 8192 * shard;
        if let Some(effects) = &mut self.effects {
            let mut duration = vec![[0; 8]; 8192];
            rows(files(data, stage, "lives")[shard].clone(), |_, r| {
                if r[5] == "A" {
                    duration[n(r[0]) - start][n(r[4])] = n(r[7]);
                }
            })?;
            rows(files(data, stage, "copies")[shard].clone(), |_, r| {
                let root = n(r[0]);
                let k = n(r[1]);
                let b = n(r[2]);
                let (old, _, boundary) = assignment[root - base(stage)].unwrap();
                let life = duration[root - start][k + 4 * b];
                let panel = (root - base(stage)) / 256;
                let price = 4 * (k % 2);
                write!(
                    effects,
                    "{},{panel},{price},{old},{boundary},{life}",
                    r.join(",")
                )
                .unwrap();
                // Keep censored assignments and their raw outcomes. The energy
                // decomposition is undefined if any factual copy collapsed.
                let [p, o, w, s, t, u] = [7, 15, 23, 31, 39, 47].map(|j| int(r[j]));
                if r[3] != "0" || [p, o, s, t].iter().any(|&e| e <= 0) {
                    writeln!(effects, ",,,,,,,,,False,-1").unwrap();
                    return;
                }
                let pattern = [p, o, s, t]
                    .iter()
                    .fold(0, |v, x| 2 * v + i32::from(x - int(r[4]) <= -12));
                for x in [
                    w - p,
                    o - w,
                    u - s,
                    t - u,
                    t - o,
                    u - w,
                    s - p,
                    (s - p) - (t - o),
                ] {
                    write!(effects, ",{x}").unwrap();
                }
                writeln!(effects, ",True,{pattern}").unwrap();
            })?;
        }
        let f = &mut self.decisions;
        // The archive orders decision records by root, context and offset.
        let mut raw = vec![String::new(); a.len()];
        rows(files(data, stage, "forks")[shard].clone(), |_, r| {
            raw[index(r, start)] = r.join(",");
        })?;
        for (i, x) in a.iter().enumerate() {
            let root = start + i / 16;
            let z = &x.extra;
            let k = x.k;
            let price = 4 * (k % 2);
            let offset = x.offset;
            let boundary = assignment[root - base(stage)].unwrap().2;
            let branch = if k < 4 { "Reversal" } else { "Sham" };
            let d = x.e as i32 - z.start;
            let base = if x.eligible {
                n(raw[i].split(',').nth(9).unwrap()) - 3 * x.code
            } else {
                0
            };
            if stage == 15 {
                if !x.eligible {
                    continue;
                }
                let g = self
                    .windows
                    .entry(format!(
                        "{branch},{price},{offset},{},{}",
                        x.code, z.control
                    ))
                    .or_default();
                for (slot, v) in g.iter_mut().zip([
                    1.,
                    x.d,
                    z.pay as f64,
                    z.fee as f64,
                    z.spill as f64,
                    z.ordinary as f64,
                    z.at_site().unwrap_or(0.),
                    z.error,
                    f64::from(x.cap),
                    f64::from(z.ordinary > 0),
                ]) {
                    *slot += v;
                }
                let adj = usize::from(d + z.fee > -12) + usize::from(d + z.fee >= 12);
                write!(f,"{root},{k},{offset},{},{},{},{},{},{},{},{},{},{},{},{},{d},{adj},{},{},{},{},{},{}",x.p,x.old,x.e,x.tokens,x.seen,x.budget,x.code,x.d,x.delta,x.values[1],x.values[2],u8::from(x.cap),z.high-z.low,z.movement,z.mid-z.start,x.e as i32-z.mid,z.error,opt(z.at_site())).unwrap();
                for j in 0..3 {
                    write!(
                        f,
                        ",{},{}",
                        u8::from(x.act[j]),
                        self.table[x.p][base + 3 * j].0
                    )
                    .unwrap();
                }
                write!(f, ",{},{}", z.p, x.values[0]).unwrap();
                for &v in &z.support[..3] {
                    write!(f, ",{}", u8::from(v)).unwrap();
                }
                for &v in &z.gains[1..] {
                    write!(f, ",{}", opt(v)).unwrap();
                }
            } else {
                let code = if x.live { x.code } else { 2 };
                let budget = if x.live { x.budget } else { 2 };
                write!(
                    f,
                    "{},{},{boundary},{},{},{price},{branch},{code},{},{budget}",
                    raw[i],
                    x.old,
                    boundary + offset,
                    x.p,
                    x.seen
                )
                .unwrap();
                if x.live {
                    write!(
                        f,
                        ",{d},{},{},{},{},{},{},{},{}",
                        bit(x.cap),
                        x.n,
                        z.pay,
                        z.mask,
                        z.rotate,
                        x.probs[0],
                        x.probs[1],
                        x.probs[2]
                    )
                    .unwrap();
                } else {
                    write!(f, ",,,,,,,,,").unwrap();
                }
                for j in 0..3 {
                    if x.eligible {
                        let (gap, n0, n1) = self.table[x.p][base + 3 * j];
                        write!(f, ",{},{gap},{n0},{n1}", u8::from(x.act[j])).unwrap();
                    } else {
                        write!(f, ",,,,").unwrap();
                    }
                }
                write!(
                    f,
                    ",{},{},{},{},{},{},{},{},{},{},{},{}",
                    bit(x.sampled),
                    bit(x.mixed),
                    x.q,
                    x.rotation,
                    x.delta,
                    x.memory,
                    x.values[3],
                    x.values[0],
                    x.values[5],
                    x.values[1],
                    x.values[2],
                    bit(x.act[0] != x.act[2])
                )
                .unwrap();
                for (j, i) in [4, 7, 8, 6].into_iter().enumerate() {
                    write!(f, ",{},{}", x.values[i], bit(z.support[j])).unwrap();
                }
            }
            writeln!(f).unwrap();
        }
        Ok(())
    }
    pub fn finish(self, out: &Path) -> Result {
        self.decisions.finish()?.flush()?;
        if let Some(f) = self.effects {
            f.finish()?.flush()?;
        } else {
            let mut f = output(&out.join("windows.csv"))?;
            writeln!(
                f,
                "branch,price,offset,code,controlled,n,redirect_rate,pay,fee,spill,ordinary,at_site,error,cap"
            )?;
            for (key, g) in self.windows {
                write!(f, "{key},{}", g[0])?;
                for (j, x) in g.iter().enumerate().take(9).skip(1) {
                    let den = if j == 6 { g[9] } else { g[0] };
                    write!(f, ",{}", opt((den > 0.).then_some(x / den)))?;
                }
                writeln!(f)?;
            }
            f.flush()?;
        }
        Ok(())
    }
}
