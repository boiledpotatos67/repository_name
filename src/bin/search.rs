use anyhow::{Ok, ensure};
use boiled::{
    corpus::text_files,
    index::{build_index, tokenize},
};
use clap::Parser;
use std::{collections::HashMap, path::Path, time::Instant};

/// Reads .txt files
#[derive(Parser)]
struct Args {
    /// Folder containing the .txt files to index
    path: String,
    query: String,
}

fn main() -> anyhow::Result<()> {
    let path = Args::parse();
    ensure!(
        Path::new(&path.path).is_dir(),
        "{} is not a folder (missing, or not a directory)",
        path.path
    );

    let paths = text_files(&path.path);
    let index = build_index(&paths);
    let mut empty_map: HashMap<usize, usize> = HashMap::new();

    let n = index.word_count.len() as f64;
    let average_len = index.word_count.values().sum::<usize>() as f64 / n;
    println!("average_len : {}", average_len);

    for word in tokenize(&path.query) {
        match index.words.get(&word) {
            Some(value) => {
                for (key, value) in value {
                    *empty_map.entry(*key).or_default() += value;
                }
            }
            None => continue,
        }
    }
    let mut some_new_vec: Vec<(usize, usize)> = empty_map.into_iter().collect();
    some_new_vec.sort_by(|a, b| b.1.cmp(&a.1));

    if some_new_vec.len() <= 0 {
        println!("no result found");
    } else {
        for (rank, item) in some_new_vec.iter().enumerate().take(10) {
            println!(
                "rank : {}, file_name : {:?}, score : {}",
                rank + 1,
                paths[item.0],
                item.1
            );
        }
    }

    Ok(())
}
