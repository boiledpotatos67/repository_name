use anyhow::Ok;
use boiled::{index::tokenize, storage::load_index};
use clap::Parser;
use std::{collections::HashMap, time::Instant};

/// Reads .txt files
#[derive(Parser)]
struct Args {
    /// word to search for
    query: String,
}

fn main() -> anyhow::Result<()> {
    let path = Args::parse();
    let duration = Instant::now();
    let index = load_index("index.bin")?;
    let mut empty_map: HashMap<usize, f64> = HashMap::new();

    let n = index.word_count.len() as f64;
    let average_len = index.word_count.values().sum::<usize>() as f64 / n;

    for word in tokenize(&path.query) {
        match index.words.get(&word) {
            Some(value) => {
                let idf = (n - value.len() as f64 + 0.5) / (value.len() as f64 + 0.5) + 1 as f64;
                for (key, value) in value {
                    *empty_map.entry(*key).or_default() += idf.ln() * (*value as f64 * (1.2 + 1.0))
                        / (*value as f64
                            + 1.2
                                * (1.0 - 0.75
                                    + 0.75
                                        * *index
                                            .word_count
                                            .get(&key)
                                            .expect("every indexed book has a length")
                                            as f64
                                        / average_len));
                }
            }
            None => continue,
        }
    }
    let mut some_new_vec: Vec<(usize, f64)> = empty_map.into_iter().collect();
    some_new_vec.sort_by(|a, b| b.1.total_cmp(&a.1));

    if some_new_vec.len() <= 0 {
        println!("no result found");
    } else {
        for (rank, item) in some_new_vec.iter().enumerate().take(10) {
            println!(
                "rank : {}, file_name : {:?}, score : {:.5}",
                rank + 1,
                index.paths[item.0],
                item.1
            );
        }
    }

    println!(
        "searched {} books in {:.2} seconds",
        index.word_count.len(),
        duration.elapsed().as_secs_f64()
    );

    Ok(())
}
