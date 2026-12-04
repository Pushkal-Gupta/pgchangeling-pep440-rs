//! Time the port's version and specifier operations, for comparison with bench/bench.py.
//! The inputs are the 1,000 version strings in bench/inputs.json, cycled. Each figure is
//! the best of five runs.
//!
//!     cargo run --release --example bench

use std::hint::black_box;
use std::time::Instant;

use pgchangeling_pep440::json::{self, Value};
use pgchangeling_pep440::{SpecifierSet, Version};

const N: usize = 100_000;

fn best(mut run: impl FnMut()) -> f64 {
    (0..5)
        .map(|_| {
            let t = Instant::now();
            run();
            t.elapsed().as_secs_f64()
        })
        .fold(f64::MAX, f64::min)
}

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/bench/inputs.json");
    let Value::Arr(items) = json::parse(&std::fs::read_to_string(path).unwrap()).unwrap() else {
        panic!("inputs.json is a list");
    };
    let texts: Vec<String> = items
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    let stream: Vec<&str> = texts.iter().cycle().take(N).map(String::as_str).collect();
    let spec = SpecifierSet::new(">=1.0, !=1.3.*, <50", None).unwrap();
    let rounds = N / texts.len();

    let parse = best(|| {
        for s in &stream {
            black_box(Version::parse(black_box(s)).unwrap().to_string());
        }
    });
    let parsed: Vec<Version> = texts.iter().map(|s| Version::parse(s).unwrap()).collect();
    let sort = best(|| {
        for _ in 0..rounds {
            let mut v = parsed.clone();
            v.sort();
            black_box(v);
        }
    });
    let contains = best(|| {
        for s in &stream {
            black_box(spec.contains(black_box(*s), None, None).unwrap());
        }
    });
    let filter = best(|| {
        for _ in 0..rounds {
            black_box(spec.filter(black_box(&texts), None).unwrap());
        }
    });
    println!("Rust, pgchangeling-pep440 {}", env!("CARGO_PKG_VERSION"));
    for (name, t) in [
        ("parse+str", parse),
        ("sort", sort),
        ("contains", contains),
        ("filter", filter),
    ] {
        println!("{name:10} {:9.1} ms for {N} items", t * 1000.0);
    }
}
