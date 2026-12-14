use crate::index::{Index, tokenize};
use std::collections::HashMap;

pub fn search(index: &Index, query: &str) -> Vec<(usize, f64)> {
    let mut empty_map: HashMap<usize, f64> = HashMap::new();

    let n = index.word_count.len() as f64;
    let average_len = index.word_count.values().sum::<usize>() as f64 / n;

    for word in tokenize(query) {
        match index.words.get(&word) {
            Some(value) => {
                let idf = (n - value.len() as f64 + 0.5) / (value.len() as f64 + 0.5) + 1.0;
                for (key, value) in value {
                    *empty_map.entry(*key).or_default() += idf.ln() * (*value as f64 * (1.2 + 1.0))
                        / (*value as f64
                            + 1.2
                                * (1.0 - 0.75
                                    + 0.75
                                        * *index
                                            .word_count
                                            .get(key)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::text_files;
    use crate::index::{build_index, tokenize};

    #[test]
    fn whale_ranks_moby_dick_first() {
        let index = build_index(&text_files("./small/"));
        let results = search(&index, "whale");
        let first = &index.paths[results[0].0];
        assert!(first.ends_with("moby_dick.txt"));
    }

    #[test]
    fn results_are_sorted_by_score() {
        let index = build_index(&text_files("./small/"));
        let results = search(&index, "white whale ship");
        assert!(results.windows(2).all(|pair| pair[0].1 >= pair[1].1));
    }

    #[test]
    fn unknown_word_returns_nothing() {
        let index = build_index(&text_files("./small/"));
        assert!(search(&index, "zzqx").is_empty());
        assert!(search(&index, "").is_empty());
    }

    #[test]
    fn query_is_case_and_punctuation_insensitive() {
        let index = build_index(&text_files("./small/"));
        assert_eq!(search(&index, "whale"), search(&index, "WHALE!"));
    }

    fn index_of(books: &[&str]) -> Index {
        let mut index = build_index(&[]);
        for (i, text) in books.iter().enumerate() {
            let mut counts = HashMap::new();
            for word in tokenize(text) {
                *counts.entry(word).or_default() += 1;
            }
            index.add_counts(std::path::PathBuf::from(format!("{i}.txt")), counts);
        }
        index
    }

    fn score_of(results: &[(usize, f64)], book: usize) -> f64 {
        results.iter().find(|r| r.0 == book).unwrap().1
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn bm25_score_matches_the_formula() {
        let index = index_of(&["a b", "a"]);
        let results = search(&index, "b");
        let idf = ((2.0 - 1.0 + 0.5) / (1.0 + 0.5) + 1.0_f64).ln();
        let expected = idf * (1.0 * 2.2) / (1.0 + 1.2 * (1.0 - 0.75 + 0.75 * 2.0 / 1.5));
        assert_eq!(1, results.len());
        assert_eq!(0, results[0].0);
        assert!(close(expected, results[0].1));
    }

    #[test]
    fn only_books_containing_a_query_word_are_returned() {
        let index = index_of(&["whale sea", "cat dog", "whale"]);
        let mut books: Vec<usize> = search(&index, "whale").iter().map(|r| r.0).collect();
        books.sort();
        assert_eq!(vec![0, 2], books);
    }

    #[test]
    fn rare_words_count_more_than_common_ones() {
        let index = index_of(&["common rare", "common", "common", "common"]);
        let results = search(&index, "common rare");
        let rare_only = score_of(&search(&index, "rare"), 0);
        let common_only = score_of(&search(&index, "common"), 0);
        assert!(rare_only > common_only);
        assert_eq!(0, results[0].0);
    }

    #[test]
    fn more_occurrences_score_higher_with_the_same_length() {
        let index = index_of(&["whale whale whale x", "whale x x x"]);
        let results = search(&index, "whale");
        assert!(score_of(&results, 0) > score_of(&results, 1));
    }

    #[test]
    fn shorter_books_score_higher_for_the_same_count() {
        let index = index_of(&["whale", "whale x x x x x x x x x"]);
        let results = search(&index, "whale");
        assert!(score_of(&results, 0) > score_of(&results, 1));
    }

    #[test]
    fn term_frequency_saturates() {
        let index = index_of(&["w", "w w w w w w w w w w", "x"]);
        let results = search(&index, "w");
        let ratio = score_of(&results, 1) / score_of(&results, 0);
        assert!(ratio < 10.0);
    }

    #[test]
    fn multi_word_score_is_the_sum_of_single_word_scores() {
        let index = index_of(&["white whale ship", "white sea", "ship"]);
        let both = search(&index, "white ship");
        let white = search(&index, "white");
        let ship = search(&index, "ship");
        assert!(close(
            score_of(&white, 0) + score_of(&ship, 0),
            score_of(&both, 0)
        ));
    }

    #[test]
    fn repeating_a_query_word_counts_it_twice() {
        let index = index_of(&["whale sea", "sea"]);
        let once = score_of(&search(&index, "whale"), 0);
        let twice = score_of(&search(&index, "whale whale"), 0);
        assert!(close(2.0 * once, twice));
    }

    #[test]
    fn equal_scores_are_ordered_by_book_id() {
        let index = index_of(&["x", "whale", "whale", "whale"]);
        let books: Vec<usize> = search(&index, "whale").iter().map(|r| r.0).collect();
        assert_eq!(vec![1, 2, 3], books);
    }

    #[test]
    fn word_in_every_book_still_scores_positive() {
        let index = index_of(&["the whale", "the sea", "the ship"]);
        let results = search(&index, "the");
        assert_eq!(3, results.len());
        assert!(results.iter().all(|r| r.1 > 0.0));
    }

    #[test]
    fn empty_index_returns_nothing() {
        let index = build_index(&[]);
        assert!(search(&index, "whale").is_empty());
    }

    #[test]
    fn newly_added_book_changes_existing_scores() {
        let mut index = index_of(&["whale sea", "sea"]);
        let before = score_of(&search(&index, "whale"), 0);
        let mut counts = HashMap::new();
        counts.insert("whale".to_string(), 1);
        index.add_counts(std::path::PathBuf::from("new.txt"), counts);
        let after = score_of(&search(&index, "whale"), 0);
        assert!(after < before);
    }
}

