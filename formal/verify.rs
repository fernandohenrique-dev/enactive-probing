//! Offline proof pilot. Run from this package with a fresh external directory.
//! The auditor never writes to the package. Each case builds from sources.
#![forbid(unsafe_code)]

mod controls;
use std::{env, fs, path::Path, process::Command, time::Instant};

const PROOFS: &str = include_str!("Proofs.lean");
const AUDIT: &str = include_str!("Audit.lean");
const PIN: &str = include_str!("lean-toolchain");

fn command(dir: &Path, args: &[&str]) -> (bool, String) {
    let start = Instant::now();
    let out = Command::new("lake")
        .args(args)
        .current_dir(dir)
        .env("TMPDIR", dir.join("tmp"))
        .env_remove("LEAN_PATH")
        .env_remove("LEAN_SRC_PATH")
        .env_remove("ELAN_TOOLCHAIN")
        .output()
        .expect("cannot start Lake");
    let log = format!(
        "{}{}",
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap()
    );
    let exit = out.status.code().expect("interrupted command");
    println!(
        "lake {} exit={exit} seconds={:.6}\n{log}",
        args.join(" "),
        start.elapsed().as_secs_f64()
    );
    (exit == 0, log)
}

fn check_axioms(text: &str) -> Result<(), String> {
    for name in controls::TARGETS {
        let prefix = format!("'{name}' ");
        let lines: Vec<_> = text
            .lines()
            .filter_map(|l| l.trim().strip_prefix(&prefix))
            .collect();
        if lines.len() != 1 {
            return Err(format!("{name}: missing or repeated axiom report"));
        }
        if lines[0] == "does not depend on any axioms" {
            continue;
        }
        let Some(list) = lines[0]
            .strip_prefix("depends on axioms: [")
            .and_then(|s| s.strip_suffix(']'))
        else {
            return Err(format!("{name}: unrecognized axiom report"));
        };
        for ax in list.split(',').map(str::trim) {
            if !matches!(ax, "propext" | "Classical.choice" | "Quot.sound") {
                return Err(format!("{name}: disallowed {ax}"));
            }
        }
    }
    Ok(())
}

enum Case {
    Valid,
    Missing,
    Hole,
}

fn verify(root: &Path, name: &str, case: Case) {
    let decl = format!("theorem {name} ");
    assert_eq!(PROOFS.matches(&decl).count(), 1);
    let (label, source) = match case {
        Case::Valid => ("clean".to_string(), PROOFS.to_owned()),
        Case::Missing => (
            format!("missing-{name}"),
            PROOFS.replacen(&decl, &format!("theorem {name}_removed "), 1),
        ),
        Case::Hole => {
            let start = PROOFS.find(&decl).unwrap();
            let body = start + PROOFS[start..].find(":= by").unwrap();
            let end = PROOFS[body..]
                .find("\n\n")
                .map_or(PROOFS.len(), |len| body + len);
            (
                format!("hole-{name}"),
                format!("{}:= by\n  sorry\n{}", &PROOFS[..body], &PROOFS[end..]),
            )
        }
    };
    println!("case={label}");
    let dir = root.join(&label);
    fs::create_dir(&dir).unwrap();
    fs::create_dir(dir.join("tmp")).unwrap();
    for (file, bytes) in [
        ("lakefile.toml", include_str!("lakefile.toml")),
        ("lean-toolchain", PIN),
        ("lake-manifest.json", include_str!("lake-manifest.json")),
        ("Audit.lean", AUDIT),
        ("Proofs.lean", &source),
    ] {
        fs::write(dir.join(file), bytes).unwrap();
    }
    let (built, build_log) = command(&dir, &["build"]);
    assert!(built, "a build failure cannot count as rejection");
    assert_eq!(
        fs::read_to_string(dir.join("lake-manifest.json")).unwrap(),
        include_str!("lake-manifest.json")
    );
    assert_eq!(fs::read_to_string(dir.join("lean-toolchain")).unwrap(), PIN);
    let (checked, audit) = command(&dir, &["env", "lean", "Audit.lean"]);
    match case {
        Case::Valid => {
            assert!(checked);
            assert!(!build_log.contains("warning:") && !audit.contains("warning:"));
            check_axioms(&audit).expect("invalid trust boundary");
            println!("PASS exact types and axiom reports");
        }
        Case::Missing => {
            assert!(
                !checked
                    && audit.lines().any(|l| l.contains("Audit.lean:")
                        && l.contains(name)
                        && l.to_lowercase().contains("unknown"))
            );
            println!("PASS rejected missing theorem {name}");
        }
        Case::Hole => {
            assert!(checked, "the proof-hole control must reach the axiom check");
            assert_eq!(
                check_axioms(&audit),
                Err(format!("{name}: disallowed sorryAx"))
            );
            println!("PASS rejected sorryAx in {name} despite successful Lean exit");
        }
    }
}

fn main() {
    let start = Instant::now();
    let root = env::args_os().nth(1).expect("supply fresh external path");
    let root = Path::new(&root);
    assert!(root.is_absolute());
    fs::create_dir(root).expect("require new directory");
    println!("toolchain={} synthetic controls only", PIN.trim());
    verify(root, controls::TARGETS[0], Case::Valid);
    for &name in controls::TARGETS {
        verify(root, name, Case::Missing);
        verify(root, name, Case::Hole);
    }
    let check = Instant::now();
    controls::run();
    println!(
        "PASS synthetic Rust checks seconds={:.6}",
        check.elapsed().as_secs_f64()
    );
    println!("PASS pilot seconds={:.6}", start.elapsed().as_secs_f64());
}
