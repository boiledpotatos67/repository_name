use anyhow::{Ok, ensure};
use boiled::{corpus::text_files, index::one_book};
use clap::Parser;
use rayon::prelude::*;
use std::{collections::HashMap, path::Path, time::Instant};

/// Reads .txt files
#[derive(Parser)]
struct Args {
    /// Folder containing the .txt files to index
    path: String,
}

#[derive(Default)]
struct Accumaltor {
    index: HashMap<String, HashMap<usize, usize>>,
    count: usize,
    skipped: usize,
}

fn main() -> anyhow::Result<()> {
    // rayon::ThreadPoolBuilder::new()
    //     .num_threads(4)
    //     .build_global()?;
    let path = Args::parse();
    ensure!(
        Path::new(&path.path).is_dir(),
        "{} is not a folder (missing, or not a directory)",
        path.path
    );
    let result = text_files(&path.path);

    // let parllel_time = Instant::now();

    // let (count, skipped): (usize, usize) = result
    // .par_iter()
    // .fold(
    // || (0usize, 0usize),
    // |(acc, skipped), x| match one_book(x) {
    // std::result::Result::Ok(value) => (acc + value.values().sum::<usize>(), skipped),
    // Err(e) => {
    // eprintln!("{}", e);
    // (acc, skipped + 1)
    // }
    // },
    // )
    // .reduce(|| (0, 0), |(a1, s1), (a2, s2)| (a1 + a2, s1 + s2));

    let start = Instant::now();
    let something: Accumaltor = result
        .par_iter()
        .enumerate()
        .fold(
            || Accumaltor::default(),
            |mut acc, x| {
                match one_book(x.1) {
                    std::result::Result::Ok(value) => {
                        for (word, counting) in value {
                            acc.count += counting;
                            acc.index.entry(word).or_default().insert(x.0, counting);
                        }
                    }
                    Err(e) => {
                        eprintln!("{}", e);
                        acc.skipped += 1;
                    }
                }
                acc
            },
        )
        .reduce(
            || Accumaltor::default(),
            |mut a, mut b| {
                a.count += b.count;
                a.skipped += b.skipped;

                if a.index.len() > b.index.len() {
                    for (key, value) in b.index {
                        a.index.entry(key).or_default().extend(value);
                    }
                } else {
                    std::mem::swap(&mut a.index, &mut b.index);
                    for (key, value) in b.index {
                        a.index.entry(key).or_default().extend(value);
                    }
                }
                a
            },
        );
    let duration = start.elapsed();

    println!("total_words : {}", something.count);
    println!("skipped_files : {}", something.skipped);
    println!("unique_words : {}", something.index.len());
    println!("execution_time : {:?}", duration);

    // println!("parllel_time : {:?}", parllel_time.elapsed());
    // println!("totoal_document : {}", temp_vec.len());

    // println!("totoal_words : {}", count);
    // println!("unique_words : {}", empty_filled_later.len());
    // println!("skipped : {}", skipped);
    // println!("merging_time : {:?}", merge_time.elapsed());

    Ok(())
}
