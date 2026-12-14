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

impl Index {
    pub fn add_counts(&mut self, path: PathBuf, counts: HashMap<String, usize>) -> usize {
        let document_id = self.paths.len();

        for (word, coutning) in counts {
            self.total_words += coutning;
            *self.word_count.entry(document_id).or_default() += coutning;
            self.words
                .entry(word)
                .or_default()
                .insert(document_id, coutning);
        }
        self.paths.push(path);
        document_id
    }

    pub fn add_book(&mut self, path: PathBuf) -> Result<usize> {
        let counts = one_book(&path)?;
        Ok(self.add_counts(path, counts))
    }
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
    let (map_tx, map_rx) =
        crossbeam_channel::bounded::<(usize, Result<HashMap<String, usize>>)>(100);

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::text_files;
    use crate::search::search;

    #[test]
    fn build_index_from_small() {
        let paths = text_files("./small/");
        let mut index = build_index(&paths);
        assert_eq!(50, index.paths.len());
        assert_eq!(50, index.word_count.len());
        assert!(search(&index, "sherlock").is_empty());

        let something = index
            .add_book(PathBuf::from("./corpus/pg1661.txt"))
            .unwrap();

        assert_eq!(51, index.paths.len());
        assert_eq!(51, index.word_count.len());
        assert_eq!(50, something);
        assert_eq!(
            "./corpus/pg1661.txt",
            index.paths[something].to_str().unwrap()
        );

        let results = search(&index, "sherlock");
        assert_eq!(1, results.len());
        assert_eq!(something, results[0].0);
    }
}
