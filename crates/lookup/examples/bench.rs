//! Times lookups on real packs, which are too big for the repo:
//! `cargo run --release -p tolk-lookup --example bench -- <pack>... [-- <query>...]`.
//! Each query runs many times; its median and slowest time are printed.

use std::path::Path;
use std::time::{Duration, Instant};

use tolk_lookup::Lookup;
use tolk_pack::Pack;

/// Queries for a Russian pack: a short and a long prefix, an exact headword, a form, typos.
const QUERIES: &[&str] = &[
    "п",
    "соба",
    "собака",
    "собаки",
    "сабака",
    "сбоака",
    "достопримечательность",
    "достопремечательнасть",
];
const RUNS: usize = 200;
const LIMIT: usize = 50;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (paths, queries) = match args.iter().position(|arg| arg == "--") {
        Some(split) => (&args[..split], args[split + 1..].to_vec()),
        None => (&args[..], QUERIES.iter().map(|q| (*q).to_owned()).collect()),
    };

    let start = Instant::now();
    let packs: Vec<Pack> = paths
        .iter()
        .map(|path| Pack::open(Path::new(path)).unwrap())
        .collect();
    println!("open {} pack(s): {:?}", packs.len(), start.elapsed());
    let start = Instant::now();
    let lookup = Lookup::new(packs);
    println!("Lookup::new: {:?}", start.elapsed());

    for query in &queries {
        let hits = lookup.search(query, LIMIT).unwrap();
        let mut times: Vec<Duration> = (0..RUNS)
            .map(|_| {
                let start = Instant::now();
                lookup.search(query, LIMIT).unwrap();
                start.elapsed()
            })
            .collect();
        times.sort();
        let best = hits
            .first()
            .map(|hit| format!("{} ({:?})", hit.preview.headword, hit.kind))
            .unwrap_or_default();
        println!(
            "{query:>24}: median {:>9.1?}, max {:>9.1?}, {:>2} hits, first {best}",
            times[RUNS / 2],
            times[RUNS - 1],
            hits.len(),
        );
    }
}
