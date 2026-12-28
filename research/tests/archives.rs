//! Run only on request. Input is the published data, never a new simulation.
use std::{env, fs, path::Path, process::Command};

#[test]
#[ignore = "replays all archived traces and runs the registered bootstrap draws"]
fn reproduce_archives() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let dest = env::temp_dir().join(format!("research-check-{}", std::process::id()));
    fs::create_dir(&dest).unwrap();
    for stage in 10..=17 {
        let archive = fs::read_dir(root.join("experiments"))
            .unwrap()
            .flatten()
            .find(|p| {
                p.file_name()
                    .to_string_lossy()
                    .starts_with(&format!("{stage}-"))
            })
            .unwrap()
            .path();
        let data = if stage >= 14 {
            archive.join("data")
        } else {
            archive.clone()
        };
        let out = dest.join(stage.to_string());
        for command in ["verify", "trace", "analyze"] {
            if stage < 13 && command == "verify" {
                continue;
            }
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_research"));
            cmd.current_dir(root).arg(stage.to_string()).arg(command);
            if command == "analyze" {
                cmd.arg(&data).arg(&out);
            }
            let response = cmd.output().unwrap();
            assert!(
                response.status.success(),
                "{stage} {command}: {}",
                String::from_utf8_lossy(&response.stderr)
            );
        }
        check_details(stage, &archive, &out);
        let compare = |name: &str| {
            assert!(
                fs::read(archive.join(name)).unwrap() == fs::read(out.join(name)).unwrap(),
                "Stage {stage} {name}"
            )
        };
        if stage == 11 {
            compare("trigger-times.csv");
        }
        if stage == 16 {
            compare("breakdown.csv");
        }
        if stage >= 14 {
            compare("survival.csv");
            compare("dashboard.csv");
        }
        if stage <= 13 {
            let original = fs::read_to_string(archive.join("README.md")).unwrap();
            let regenerated = fs::read_to_string(out.join("README.md")).unwrap();
            let rows: Vec<_> = regenerated
                .lines()
                .filter(|s| s.starts_with("| ") && s.contains('['))
                .collect();
            assert_eq!(rows.len(), [8, 40, 25, 198][stage - 10]);
            for row in rows {
                if stage == 10 {
                    let mut v = row.split('|');
                    v.next();
                    let label = v.next().unwrap();
                    let expected = original
                        .lines()
                        .find(|s| s.starts_with(&format!("|{label}|")))
                        .unwrap();
                    assert!(row.starts_with(&expected.replace('+', "")), "{row}");
                } else {
                    assert!(original.lines().any(|s| s == row), "{row}");
                }
            }
        }
        eprintln!("Stage {stage} passed.");
    }
    fs::remove_dir_all(dest).unwrap();
}

fn check_details(stage: usize, archive: &Path, dest: &Path) {
    use std::io::{BufRead, BufReader, Read};
    fn lines(path: &Path) -> impl Iterator<Item = String> {
        let raw = fs::File::open(path).unwrap();
        let input: Box<dyn Read> = if path.extension().unwrap() == "gz" {
            Box::new(flate2::read::MultiGzDecoder::new(BufReader::new(raw)))
        } else {
            Box::new(raw)
        };
        BufReader::new(input).lines().map(|r| r.unwrap())
    }
    let names: &[&str] = match stage {
        15 => &["windows.csv", "constructed.csv", "matching.csv.gz"],
        16 => &["decisions.csv.gz", "effects.csv.gz"],
        _ => &[],
    };
    for name in names {
        let path = dest.join(name);
        let mut actual = lines(&path);
        for (i, expected) in lines(&archive.join(name)).enumerate() {
            let got = actual.next().unwrap();
            let mut values = got.split(',');
            for (j, e) in expected.split(',').enumerate() {
                let s = values.next().unwrap();
                if s == e {
                    continue;
                }
                match (s.parse::<f64>(), e.parse::<f64>()) {
                    (Ok(a), Ok(b)) if (a - b).abs() < 1e-9 => (),
                    _ => panic!(
                        "{name} line {} field {} expected {e:?}, got {s:?}",
                        i + 1,
                        j + 1
                    ),
                }
            }
            assert!(values.next().is_none(), "{name} {i} extra fields");
        }
        assert!(actual.next().is_none(), "{name} extra rows");
    }
}
