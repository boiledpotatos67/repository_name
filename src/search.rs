use crate::index::{Index, tokenize};
use std::collections::HashMap;

pub fn search(index: &Index, query: &str) -> Vec<(usize, f64)> {
    let mut empty_map: HashMap<usize, f64> = HashMap::new();

    let n = index.word_count.len() as f64;
    let average_len = index.word_count.values().sum::<usize>() as f64 / n;

    for word in tokenize(&query) {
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
    some_new_vec.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    some_new_vec
}
