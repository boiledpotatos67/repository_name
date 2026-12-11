use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::PathBuf};

#[derive(Serialize, Deserialize, Debug)]
pub struct Index {
    pub words: HashMap<String, HashMap<usize, usize>>,
    pub word_count: HashMap<usize, usize>,
    pub paths: Vec<PathBuf>,
    pub total_words: usize,
    pub skipped: usize,
}

pub fn tokenize(text: &str) -> impl Iterator<Item = String> {
    text.split(|x: char| !x.is_alphanumeric())
        .filter(|x| !x.is_empty())
        .map(|x| x.to_lowercase())
}

pub fn one_book(path: &std::path::PathBuf) -> Result<HashMap<String, usize>> {
    let mut one_index: HashMap<String, usize> = HashMap::new();

    match std::fs::read_to_string(path) {
        Ok(file) => {
            for word in tokenize(&file) {
                *one_index.entry(word).or_default() += 1;
            }
            Ok(one_index)
        }
        Err(e) => Err(anyhow!("Warning: skipping file {:?}, due to : {}", path, e)),
    }
}

pub fn build_index(paths: &[PathBuf]) -> Index {
    let workers = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);

    let mut index = Index {
        words: HashMap::new(),
        word_count: HashMap::new(),
        paths: paths.to_vec(),
        total_words: 0,
        skipped: 0,
    };

    let (path_tx, path_rx) = crossbeam_channel::bounded::<(usize, &PathBuf)>(100);
    let (map_tx, map_rx) = crossbeam_channel::bounded::<(usize, Result<HashMap<String, usize>>)>(100);

    std::thread::scope(|s| {
        s.spawn(move || {
            for (book, path) in paths.iter().enumerate() {
                path_tx.send((book, path)).unwrap();
            }
        });

        for _ in 0..workers {
            let path_rx = path_rx.clone();
            let map_tx = map_tx.clone();
            s.spawn(move || {
                while let Ok((book, path)) = path_rx.recv() {
                    map_tx.send((book, one_book(path))).unwrap();
                }
            });
        }

        drop(path_rx);
        drop(map_tx);

        while let Ok((book, result)) = map_rx.recv() {
            let book_map = match result {
                Ok(value) => value,
                Err(e) => {
                    eprintln!("{}", e);
                    index.skipped += 1;
                    continue;
                }
            };

            for (word, counting) in book_map {
                index.total_words += counting;
                *index.word_count.entry(book).or_default() += counting;
                index.words.entry(word).or_default().insert(book, counting);
            }
        }
    });

    index
}
