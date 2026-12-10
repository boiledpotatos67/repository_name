use anyhow::{Result, anyhow};
use rayon::prelude::*;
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
    let temp_vec: Vec<(usize, Result<HashMap<String, usize>>)> = paths
        .par_iter()
        .enumerate()
        .map(|(i, path)| (i, one_book(path)))
        .collect();

    let mut index = Index {
        words: HashMap::new(),
        word_count: HashMap::new(),
        paths: paths.to_vec(),
        total_words: 0,
        skipped: 0,
    };

    for (book, result) in temp_vec {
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

    index
}
