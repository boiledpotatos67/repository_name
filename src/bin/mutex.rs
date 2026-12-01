use anyhow::{Ok, ensure};
use boiled::{corpus::text_files, index::one_book};
use clap::Parser;
use rayon::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{collections::HashMap, path::Path, sync::Mutex, time::Instant};

/// Reads .txt files
#[derive(Parser)]
struct Args {
    /// Folder containing the .txt files to index
    path: String,
}

fn main() -> anyhow::Result<()> {
    let path = Args::parse();
    ensure!(
        Path::new(&path.path).is_dir(),
        "{} is not a folder (missing, or not a directory)",
        path.path
    );
    let result = text_files(&path.path);
    let empty_filled_later: Mutex<HashMap<String, HashMap<usize, usize>>> =
        Mutex::new(HashMap::new());
    let refrence = &empty_filled_later;

    let skipped = AtomicUsize::new(0);
    let count = AtomicUsize::new(0);

    let skipped_ref = &skipped;
    let count_ref = &count;

    let parllel_time = Instant::now();
    let temp_vec: Vec<(usize, anyhow::Result<HashMap<String, usize>>)> = result
        .par_iter()
        .enumerate()
        .map(|(i, path)| (i, one_book(path)))
        .collect();

    println!("parllel_time : {:?}", parllel_time.elapsed());
    println!("totoal_document : {}", temp_vec.len());

    let merge_time = Instant::now();

    rayon::scope(|s| {
        for item in temp_vec {
            s.spawn(move |_| {
                match item.1 {
                    std::result::Result::Ok(value) => {
                        for (word, counting) in value {
                            count_ref.fetch_add(counting, Ordering::Relaxed);
                            refrence
                                .lock()
                                .unwrap()
                                .entry(word)
                                .or_default()
                                .insert(item.0, counting);
                        }
                    }
                    Err(e) => {
                        eprintln!("{}", e);
                        skipped_ref.fetch_and(1, Ordering::Relaxed);
                    }
                };
            });
        }
    });

    println!("totoal_words : {}", count.load(Ordering::Relaxed));
    println!(
        "unique_words : {}",
        empty_filled_later.lock().unwrap().len()
    );
    println!("skipped : {}", skipped.load(Ordering::Relaxed));
    println!("merging_time : {:?}", merge_time.elapsed());

    Ok(())
}
