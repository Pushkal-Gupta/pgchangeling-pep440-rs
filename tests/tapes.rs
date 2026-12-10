//! Replays every tape in `shadow/` through the adapter, in process, and requires every
//! call to match: the same result (compared exactly), or the same exception type.
//! `cargo test -- --nocapture` prints the count for each tape.

use std::fs;
use std::path::Path;

use pgchangeling_pep440::adapter::answer;
use pgchangeling_pep440::json::{self, Value};

fn replay(path: &Path) -> (usize, Vec<String>) {
    let text = fs::read_to_string(path).expect("tape");
    let mut total = 0;
    let mut wrong = Vec::new();
    for line in text.split('\n').filter(|l| !l.trim().is_empty()) {
        total += 1;
        let call = json::parse(line).expect("tape line");
        let got = answer(&call);
        let ok = match call.get("error") {
            Some(Value::Str(err)) => got.get("error") == Some(&Value::Str(err.clone())),
            _ => got.get("result") == Some(call.get("result").unwrap_or(&Value::Null)),
        };
        if !ok && wrong.len() < 20 {
            let short: String = line.chars().take(300).collect();
            wrong.push(format!("{short}\n    got {got}"));
        } else if !ok {
            wrong.push(String::new());
        }
    }
    (total, wrong)
}

#[test]
fn every_tape_matches() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("shadow");
    if !dir.exists() {
        // The crate published on crates.io leaves the tapes out; the repository has them.
        println!("no shadow/ directory: the tapes are in the git repository");
        return;
    }
    let mut tapes: Vec<_> = fs::read_dir(&dir)
        .expect("shadow/")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
        // shadow/ledger.jsonl is the release gate's verdict log, not a tape.
        .filter(|p| p.file_name().is_some_and(|n| n != "ledger.jsonl"))
        .collect();
    tapes.sort();
    assert!(!tapes.is_empty(), "no tapes in shadow/");
    let mut failed = Vec::new();
    for tape in &tapes {
        let start = std::time::Instant::now();
        let (total, wrong) = replay(tape);
        let ms = start.elapsed().as_secs_f64() * 1000.0;
        let name = tape.file_name().unwrap().to_string_lossy();
        println!(
            "{name}: {} of {total} calls match ({ms:.0} ms in process)",
            total - wrong.len()
        );
        if !wrong.is_empty() {
            for w in wrong.iter().filter(|w| !w.is_empty()) {
                println!("  {w}");
            }
            failed.push(format!("{name}: {} of {total} differ", wrong.len()));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("; "));
}
