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
    let (worker_tx, reciver_rx) = crossbeam_channel::bounded(100);

    let producer = thread::spawn(move || {
        for (index, path) in result.into_iter().enumerate() {
            sender.send((index, path)).unwrap();
        }
    });
    let mut workers = Vec::new();

    for _ in 0..4 {
        let clone_0 = reciever.clone();
        let clone_1 = worker_tx.clone();

        let worker = thread::spawn(move || {
            while let std::result::Result::Ok(message) = clone_0.recv() {
                let small_map = one_book(&message.1);
                clone_1.send((message.0, small_map)).unwrap();
            }
        });

        workers.push(worker);
    }

    drop(worker_tx);
    let merger = thread::spawn(move || {
        let mut count: usize = 0;
        let mut skipped: usize = 0;
        let mut big_indes: HashMap<String, HashMap<usize, usize>> = HashMap::new();

        while let std::result::Result::Ok(message) = reciver_rx.recv() {
            match message.1 {
                std::result::Result::Ok(value) => {
                    for (word, counting) in value {
                        count += counting;
                        big_indes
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
        (big_indes, skipped, count)
    });

    producer.join().unwrap();
    for worker in workers {
        worker.join().unwrap();
    }
    let results = merger.join().unwrap();
    let duration = start.elapsed();

    println!("total_words : {}", results.2);
    println!("skipped : {}", results.1);
    println!("unique_words : {}", results.0.len());
    println!("execution_time : {:?}", duration);

    Ok(())
}
