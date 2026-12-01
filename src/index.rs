use anyhow::{Result, anyhow};
use std::collections::HashMap;

/// Splits text into lowercase words (runs of alphanumeric characters).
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
