use super::*;
use flate2::{Compression, write::GzEncoder};
use std::process::{Command, Stdio};
fn compressed(file: &Path) -> io::Result<GzEncoder<BufWriter<File>>> {
    Ok(GzEncoder::new(output(file)?, Compression::new(5)))
}
fn shard(raw: &Path, file: &Path, name: &str, start: usize, width: usize) -> Result {
    let mut out = compressed(file)?;
    let mut hash = Sha256::new();
    let mut header = String::new();
    let mut buf = vec![0; 1 << 20];
    for i in start..start + width {
        let mut f = BufReader::new(File::open(raw.join(format!("{i:03}-{name}.csv")))?);
        let mut h = String::new();
        f.read_line(&mut h)?;
        if !h.ends_with('\n') {
            return Err("truncated header".into());
        }
        if i == start {
            header = h.clone();
            out.write_all(h.as_bytes())?;
            hash.update(h.as_bytes());
        }
        if h != header {
            return Err("panel headers differ".into());
        }
        loop {
            let n = f.read(&mut buf)?;
            if n == 0 {
                break;
            }
            hash.update(&buf[..n]);
            out.write_all(&buf[..n])?;
        }
    }
    out.finish()?.flush()?;
    assert_eq!(format!("{:x}", hash.finalize()), digest(input(file)?)?);
    Ok(())
}
pub fn pack(stage: usize, raw: &Path, dest: &Path, log: Option<&String>) -> Result {
    fs::create_dir(dest)?;
    let mut names = vec![
        "lives", "training", "tables", "slots", "scores", "forks", "trace",
    ];
    match stage {
        15 => names.push("ledger"),
        16 => names.extend(["ledger", "copies", "reasons"]),
        17 => names.extend(["bits", "charge", "copies", "stats", "windows"]),
        _ => {}
    }
    for stop in (8..=128).step_by(8) {
        if let Some(log) = log {
            loop {
                let lines = fs::read_to_string(log)?;
                if lines.contains("panic") || lines.contains("Error") {
                    return Err("collection failed".into());
                }
                let done: std::collections::HashSet<_> = lines
                    .lines()
                    .filter_map(|s| {
                        s.strip_prefix("Completed controller ")?
                            .split_whitespace()
                            .last()?
                            .parse::<usize>()
                            .ok()
                    })
                    .collect();
                if (0..stop).all(|i| done.contains(&i)) {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_secs(2));
            }
        }
        for &name in &names {
            let width = match (stage, name) {
                (17, _) | (15 | 16, "trace") => 8,
                (_, "slots" | "scores" | "lives") => 32,
                (14, _) | (_, "training" | "tables") => 128,
                _ => 32,
            };
            if stop % width != 0 {
                continue;
            }
            let key = if width == 128 {
                name.to_owned()
            } else {
                format!("{name}-{:03}", stop - width)
            };
            shard(
                raw,
                &dest.join(format!("{key}.csv.gz")),
                name,
                stop - width,
                width,
            )?;
            println!("Verified {key}");
        }
    }
    Ok(())
}
pub fn collect(stage: usize, dest: &Path) -> Result {
    fs::create_dir(dest)?;
    let bin = std::env::current_exe()?.with_file_name("embodied-mind-rust");
    if stage < 13 {
        let names = match stage {
            10 => ["assays", "trace", "diagnostics"],
            11 => ["blocks", "trace", ""],
            12 => ["scores", "online", "matched"],
            _ => unreachable!(),
        };
        for (file, flag) in
            names
                .into_iter()
                .zip([None, Some("--acquisition"), Some("--diagnostics")])
        {
            if file.is_empty() {
                continue;
            }
            let mut f = compressed(&dest.join(format!("{file}.csv.gz")))?;
            let mut child = Command::new(&bin)
                .args(["--stage", &stage.to_string()])
                .args(flag)
                .stdout(Stdio::piped())
                .spawn()?;
            let size = io::copy(&mut child.stdout.take().unwrap(), &mut f)?;
            if !child.wait()?.success() || size == 0 {
                return Err("export failed".into());
            }
            f.finish()?.flush()?;
        }
        return Ok(());
    }
    let mut ledger = compressed(&dest.join("slots.csv.gz"))?;
    for (name, flag) in [
        ("scores", None),
        ("online", Some("--acquisition")),
        ("matched", Some("--diagnostics")),
    ] {
        let mut files = Vec::new();
        for p in ["R", "S", "C"] {
            files.push(compressed(&dest.join(format!("{p}-{name}.csv.gz")))?);
        }
        let mut child = Command::new(&bin)
            .args(["--stage", "13"])
            .args(flag)
            .stdout(Stdio::piped())
            .spawn()?;
        let mut source = BufReader::new(child.stdout.take().unwrap());
        let mut line = String::new();
        let mut header = true;
        while source.read_line(&mut line)? > 0 {
            let (p, mut rest) = line.split_once(',').ok_or("missing policy")?;
            if name == "scores" {
                let end = rest
                    .match_indices(',')
                    .nth(11)
                    .ok_or("missing ledger columns")?
                    .0;
                let pre = &rest[..end];
                rest = &rest[end + 1..];
                if header {
                    writeln!(ledger, "policy,root,branch,{pre}")?
                } else if !pre.starts_with(',') {
                    let mut it = rest.split(',');
                    writeln!(
                        ledger,
                        "{p},{},{},{pre}",
                        it.next().unwrap(),
                        it.nth(2).unwrap()
                    )?;
                }
            }
            if header {
                for f in &mut files {
                    f.write_all(rest.as_bytes())?;
                }
                header = false;
            } else {
                files[match p {
                    "R" => 0,
                    "S" => 1,
                    "C" => 2,
                    _ => return Err("unknown policy".into()),
                }]
                .write_all(rest.as_bytes())?;
            }
            line.clear();
        }
        if header || !child.wait()?.success() {
            return Err("Stage 13 export failed".into());
        }
        for f in files {
            f.finish()?.flush()?;
        }
    }
    ledger.finish()?.flush()?;
    Ok(())
}
#[test]
fn round_trip_and_reject_different_headers() {
    let p = std::env::temp_dir().join(format!("research-{}", std::process::id()));
    fs::create_dir(&p).unwrap();
    for i in 0..2 {
        fs::write(p.join(format!("{i:03}-a.csv")), format!("x,y\n{i},2\n")).unwrap();
    }
    let f = p.join("a.csv.gz");
    shard(&p, &f, "a", 0, 2).unwrap();
    assert_eq!(
        io::read_to_string(input(&f).unwrap()).unwrap(),
        "x,y\n0,2\n1,2\n"
    );
    fs::write(p.join("001-a.csv"), "wrong\n").unwrap();
    assert!(shard(&p, &p.join("b.csv.gz"), "a", 0, 2).is_err());
    fs::remove_dir_all(p).unwrap();
}
