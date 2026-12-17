use anyhow::{Ok, ensure};
use boiled::{corpus::text_files, index::one_book};
use clap::Parser;
use std::{collections::HashMap, path::Path, thread, time::Instant};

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
    let start = Instant::now();
    let (sender, reciever) = crossbeam_channel::bounded(100);

    let producer = thread::spawn(move || {
        for (index, path) in result.into_iter().enumerate() {
            sender.send((index, path)).unwrap();
        }
    });

    let consumer = thread::spawn(move || {
        let mut skipped: usize = 0;
        let mut count: usize = 0;
        let mut bigindex: HashMap<String, HashMap<usize, usize>> = HashMap::new();

        while let std::result::Result::Ok(message) = reciever.recv() {
            match one_book(&message.1) {
                std::result::Result::Ok(value) => {
                    for (word, counting) in value {
                        count += counting;

                        bigindex
                            .entry(word)
                            .or_default()
                            .insert(message.0, counting);
                    }
                }
                Err(e) => {
                    eprintln!("{}", e);
                    skipped += 1;
                }
            }
        }

        (bigindex, skipped, count)
    });

    producer.join().unwrap();
    let results = consumer.join().unwrap();
    let duration = start.elapsed();

    println!("total_words : {}", results.2);
    println!("skipped : {}", results.1);
    println!("unique_words : {}", results.0.len());
    println!("execution_time : {:?}", duration);

    Ok(())
}
