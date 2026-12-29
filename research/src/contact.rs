//! Independent reconstruction from Stage 21 archive streams.
use super::*;
use std::collections::BTreeMap;
mod audit;
mod inference;
mod report;
const FILES: [&str; 6] = ["life", "positions", "checks", "assays", "trace", "visits"];
const ARMS: [&str; 4] = ["EE", "UE", "EU", "UU"];
const GROUPS: [&str; 11] = [
    "pooled",
    "AA",
    "AH",
    "HA",
    "HH",
    "old_A",
    "old_B",
    "low_free",
    "low_paid",
    "high_free",
    "high_paid",
];
type Panel = [[[i64; 8]; 4]; 11];
type Series = BTreeMap<String, Vec<[i64; 2]>>;
#[derive(Default)]
struct Totals {
    panels: Vec<Panel>,
    secondary: Series,
    counts: BTreeMap<String, i64>,
}
fn mode(s: &str) -> usize {
    match s {
        "bench" => 1,
        "full" => 128,
        _ => panic!("expected full or bench"),
    }
}
pub(super) fn run(args: &[String]) -> Result {
    match args {
        [op,src,dest] if op=="report" => report::render(Path::new(src),Path::new(dest)),
        [op,src,dest,size] if op=="pack" => temporal::pack(src.as_ref(),dest.as_ref(),mode(size),&FILES),
        [op,src,dest,size] if op=="analyze" => analyze(Path::new(src),Path::new(dest),mode(size)),
        [op,src,dest] if op=="verify" => inference::verify(Path::new(src),Path::new(dest)),
        _ => Err("research 21 pack RAW DATA bench|full / analyze DATA OUTPUT bench|full / verify OUTPUT CHECK / report OUTPUT TABLES.md".into()),
    }
}

fn analyze(dir: &Path, out: &Path, count: usize) -> Result {
    fs::create_dir(out)?;
    let mut all = Totals::default();
    let timer = std::time::Instant::now();

    let mut manifest = output(&out.join("manifest.csv"))?;
    writeln!(
        manifest,
        "panel,stream,raw_bytes,packed_bytes,raw_sha256,packed_sha256"
    )?;
    for i in 0..count {
        let p = dir.join(format!("{i:03}-manifest.csv"));
        let lines = fs::read_to_string(p)?;
        assert_eq!(lines.lines().count(), 7);
        for (line, name) in lines.lines().skip(1).zip(FILES) {
            let fields: Vec<_> = line.split(',').collect();
            assert_eq!(fields[0], name);
            let path = dir.join(format!("{i:03}-{name}.csv.gz"));
            assert_eq!(path.metadata()?.len(), fields[2].parse::<u64>()?);
            assert_eq!(digest(File::open(path)?)?, fields[4]);
            writeln!(manifest, "{i},{line}")?;
        }
        audit::panel(dir, i, count == 1, &mut all)?;
        eprintln!("verified panel {i}");
    }
    manifest.flush()?;
    let mut f = output(&out.join("counts.csv"))?;
    writeln!(f, "category,arm_or_initial,world,detail,value,cases")?;
    for (key, v) in &all.counts {
        writeln!(f, "{key},{v}")?;
    }
    f.flush()?;
    eprintln!("audit seconds {:.3}", timer.elapsed().as_secs_f64());
    let timer = std::time::Instant::now();
    inference::run(out, &all)?;
    eprintln!("inference seconds {:.3}", timer.elapsed().as_secs_f64());
    Ok(())
}
