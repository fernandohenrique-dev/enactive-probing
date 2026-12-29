//! Standalone Rust archive tools. No link to the simulator or its random streams.
mod contact;
mod decisions;
mod early;
mod handoff;
mod handoff_archive;
mod late;
mod maintenance;
mod pack;
mod report;
mod stage19;
mod stats;
mod temporal;
mod trace;
mod training;
use flate2::read::MultiGzDecoder;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, BufReader, BufWriter, prelude::*},
    path::{Path, PathBuf},
};
type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
fn input(p: &Path) -> io::Result<Box<dyn Read>> {
    let f = File::open(p).inspect_err(|_| eprintln!("Cannot open {}", p.display()))?;
    Ok(if p.extension().is_some_and(|s| s == "gz") {
        Box::new(MultiGzDecoder::new(BufReader::new(f)))
    } else {
        Box::new(f)
    })
}
fn output(p: &Path) -> io::Result<BufWriter<File>> {
    Ok(BufWriter::new(File::create_new(p)?))
}
// The engine exports unquoted records. Check field counts before indexing.
fn rows(path: PathBuf, mut visit: impl FnMut(usize, &[&str])) -> io::Result<usize> {
    let mut reader = BufReader::with_capacity(131072, input(&path)?);
    let mut buf = String::new();
    reader.read_line(&mut buf)?;
    assert!(
        buf.ends_with('\n') && !buf.contains('"'),
        "Invalid header in {}",
        path.display()
    );
    let width = buf.trim_end().split(',').count();
    let mut i = 0;
    loop {
        buf.clear();
        if reader.read_line(&mut buf)? == 0 {
            break;
        }
        if width > 32 {
            let fields: Vec<_> = buf.trim_end_matches(['\n', '\r']).split(',').collect();
            assert_eq!(fields.len(), width);
            visit(i, &fields);
            i += 1;
            continue;
        }
        let mut fields = [""; 32];
        let mut n = 0;
        for value in buf.trim_end_matches(['\n', '\r']).split(',') {
            fields[n] = value;
            n += 1;
        }
        assert_eq!(n, width, "{} row {}", path.display(), i + 2);
        visit(i, &fields[..n]);
        i += 1;
    }
    assert!(i > 0, "empty {}", path.display());
    Ok(i)
}
fn n(s: &str) -> usize {
    s.parse()
        .unwrap_or_else(|_| panic!("expected index, found {s:?}"))
}
fn int(s: &str) -> i32 {
    s.parse()
        .unwrap_or_else(|_| panic!("expected integer, found {s:?}"))
}
fn digest(mut reader: impl Read) -> io::Result<String> {
    let mut hash = Sha256::new();
    io::copy(&mut reader, &mut hash)?;
    Ok(format!("{:x}", hash.finalize()))
}
fn verify(root: &Path) -> Result {
    let mut count = 0;
    for line in fs::read_to_string(root.join("SHA256SUMS"))?.lines() {
        let (expected, file) = line.split_once("  ").ok_or("invalid checksum entry")?;
        assert_eq!(digest(File::open(root.join(file))?)?, expected, "{file}");
        count += 1;
    }
    assert!(count > 0);
    println!("Verified {count} archived files.");
    Ok(())
}
fn main() -> Result {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let usage = "research STAGE verify | primary | analyze [DATA [NEW_OUTPUT]] | trace [DATA] | panels [REPORT] | report [REPORT] | pack RAW NEW_DATA [LOG] | collect NEW_DATA | breakdown REPORT NEW_CSV";
    if matches!(args.first().map(String::as_str), Some("--help" | "-h")) {
        println!("{usage}");
        return Ok(());
    }
    if args.len() < 2 {
        return Err(usage.into());
    }
    let stage = args[0].parse::<usize>().map_err(|_| usage)?;
    if stage == 21 {
        return contact::run(&args[1..]);
    }
    if stage == 20 {
        return temporal::run(&args[1..]);
    }
    if stage == 19 && args.len() == 4 && args[1] == "clarify" {
        return stage19::inference::clarify(Path::new(&args[2]), Path::new(&args[3]));
    }
    if stage == 19 && args.len() == 3 && args[1] == "report" {
        return stage19::review::write(Path::new(&args[2]));
    }
    if stage == 19 && args.len() == 3 && args[1] == "audit" {
        return stage19::accounting::run(Path::new(&args[2]));
    }
    if stage == 19 && args.len() == 4 && args[1] == "analyze" {
        return stage19::run(Path::new(&args[2]), Path::new(&args[3]));
    }
    if stage == 18 && args.len() == 4 {
        match args[1].as_str() {
            "visits" => return handoff_archive::visits(Path::new(&args[2]), Path::new(&args[3])),
            "pack" => return handoff_archive::pack(Path::new(&args[2]), Path::new(&args[3])),
            "primary" => return handoff_archive::primary(Path::new(&args[2]), Path::new(&args[3])),
            _ => (),
        }
    }
    if stage == 18 && args.len() == 4 && args[1] == "analyze" {
        return handoff::analyze(Path::new(&args[2]), Path::new(&args[3]));
    }
    if !(10..=17).contains(&stage) {
        return Err(usage.into());
    }
    let repo = Path::new(".");
    let dir = fs::read_dir(repo.join("experiments"))?
        .flatten()
        .find(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with(&format!("{stage}-"))
        })
        .ok_or("Run from the repository root")?
        .path();
    let default = if stage >= 14 {
        dir.join("data")
    } else {
        dir.clone()
    };
    let data = args.get(2).map(PathBuf::from).unwrap_or(default);
    let dest = args.get(3).map(PathBuf::from);
    match args[1].as_str() {
        "report" if stage >= 15 => {
            print!(
                "{}",
                report::render(if args.len() > 2 { &data } else { &dir }, stage)?
            );
            Ok(())
        }
        "verify" if stage >= 13 => verify(&dir),
        "pack" if stage >= 14 && dest.is_some() => {
            pack::pack(stage, &data, &dest.unwrap(), args.get(4))
        }
        "collect" if stage <= 13 && args.len() == 3 => pack::collect(stage, &data),
        "trace" => trace::audit(stage, &data),
        "panels" if stage >= 15 => {
            stats::check_panels(stage, if args.len() > 2 { &data } else { &dir })
        }
        "breakdown" if stage == 16 && dest.is_some() => late::breakdown(&data, &dest.unwrap()),
        "analyze" | "primary" => {
            if let Some(d) = &dest {
                fs::create_dir(d)?;
            }
            let out = dest.as_deref();
            if stage < 14 {
                early::analyze(stage, &data, out)
            } else {
                late::analyze(stage, &data, out, &dir)
            }
        }
        _ => Err(usage.into()),
    }
}
