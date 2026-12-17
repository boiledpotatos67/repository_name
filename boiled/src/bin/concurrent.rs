use boiled::corpus::text_files;
use boiled::index::one_book;
use boiled::search::search;
use boiled::storage::load_index;
use std::sync::{Arc, RwLock};
use std::thread;
use std::time::{Duration, Instant};

const QUERIES: [&str; 8] = [
    "whale",
    "sherlock holmes",
    "love war",
    "white whale ship",
    "the",
    "captain sea storm",
    "zzqx",
    "the old man and the sea",
];

const SECONDS: u64 = 5;
const ADD_DELAY_MS: u64 = 200;

pub fn main() -> anyhow::Result<()> {
    let some_index = load_index("index.bin")?;
    let index = Arc::new(RwLock::new(some_index));

    let searchers: usize = std::env::args()
        .nth(1)
        .and_then(|n| n.parse().ok())
        .unwrap_or(4);

    let mut reader_vec = Vec::new();
    for _ in 0..searchers {
        let cloned_index = Arc::clone(&index);
        let handle = thread::spawn(move || {
            let time = Instant::now();
            let mut count = 0;

            while time.elapsed() < Duration::from_secs(SECONDS) {
                let searchable_index = cloned_index.read().unwrap();
                search(&searchable_index, QUERIES[count % QUERIES.len()]);
                drop(searchable_index);
                count += 1;
            }
            count
        });
        reader_vec.push(handle);
    }

    let cloned_index = Arc::clone(&index);
    let handle = thread::spawn(move || {
        let files = text_files("./extra/");
        let mut max_wait = Duration::ZERO;
        let mut bookes_added = 0;

        for file in files {
            let count = match one_book(&file) {
                Ok(value) => value,
                Err(e) => {
                    eprintln!("{}", e);
                    continue;
                }
            };
            let time = Instant::now();
            let mut guard = cloned_index.write().unwrap();
            let waited = time.elapsed();

            guard.add_counts(file, count);
            drop(guard);

            if max_wait < waited {
                max_wait = waited;
            }
            bookes_added += 1;
            thread::sleep(Duration::from_millis(ADD_DELAY_MS));
        }
        (bookes_added, max_wait)
    });

    let mut finalize = 0;
    for handle in reader_vec {
        let result = handle.join().unwrap();
        finalize += result;
    }
    let results = handle.join().unwrap();

    println!(
        "total books added {}, and max time taken {:?}",
        results.0, results.1
    );

    println!(
        "total searches {} and searches per second {}",
        finalize,
        finalize / SECONDS as usize
    );

    println!("total books : {}", index.read().unwrap().paths.len());
    println!(
        "one search for sherlock : {:?}",
        search(&index.read().unwrap(), "sherlock")
    );

    Ok(())
}
