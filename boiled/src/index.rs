use anyhow::{Result, anyhow};
use indicatif::{ProgressBar, ProgressStyle};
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

    let bar = ProgressBar::new(paths.len() as u64);
    bar.set_style(
        ProgressStyle::with_template("{bar:40} {pos}/{len} books, {elapsed}")
            .expect("valid progress bar template"),
    );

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
            bar.inc(1);
            let book_map = match result {
                Ok(value) => value,
                Err(e) => {
                    bar.suspend(|| eprintln!("{}", e));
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

    bar.finish_and_clear();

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

    #[test]
    fn tokenize_splits_lowercases_and_drops_punctuation() {
        let words: Vec<String> = tokenize("Call me Ishmael. Some years ago--never mind!").collect();
        assert_eq!(
            vec!["call", "me", "ishmael", "some", "years", "ago", "never", "mind"],
            words
        );
    }

    #[test]
    fn tokenize_keeps_numbers_and_handles_empty_input() {
        let words: Vec<String> = tokenize("chapter 42, 1851").collect();
        assert_eq!(vec!["chapter", "42", "1851"], words);
        assert_eq!(0, tokenize("").count());
        assert_eq!(0, tokenize(" ... !!! ").count());
    }

    #[test]
    fn build_index_totals_match() {
        let paths = text_files("./small/");
        let index = build_index(&paths);
        assert_eq!(3443208, index.total_words);
        assert_eq!(66847, index.words.len());
        assert_eq!(0, index.skipped);
        assert_eq!(
            index.total_words,
            index.word_count.values().sum::<usize>()
        );
    }

    #[test]
    fn unreadable_file_is_skipped() {
        let paths = vec![
            PathBuf::from("./small/moby_dick.txt"),
            PathBuf::from("./small/does_not_exist.txt"),
        ];
        let index = build_index(&paths);
        assert_eq!(1, index.skipped);
        assert_eq!(1, index.word_count.len());
    }

    fn write_book(dir: &std::path::Path, name: &str, text: &str) -> PathBuf {
        let path = dir.join(name);
        std::fs::write(&path, text).unwrap();
        path
    }

    fn empty_index() -> Index {
        build_index(&[])
    }

    #[test]
    fn one_book_counts_every_word() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_book(dir.path(), "a.txt", "The whale, the WHALE! the sea.");
        let counts = one_book(&path).unwrap();
        assert_eq!(3, counts["the"]);
        assert_eq!(2, counts["whale"]);
        assert_eq!(1, counts["sea"]);
        assert_eq!(3, counts.len());
    }

    #[test]
    fn one_book_on_missing_file_is_an_error() {
        let error = one_book(&PathBuf::from("./no/such/book.txt")).unwrap_err();
        assert!(error.to_string().contains("skipping"));
    }

    #[test]
    fn one_book_on_non_utf8_file_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("binary.txt");
        std::fs::write(&path, [0xff, 0xfe, 0x00, 0x80]).unwrap();
        assert!(one_book(&path).is_err());
    }

    #[test]
    fn one_book_on_empty_file_gives_no_words() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_book(dir.path(), "empty.txt", "");
        assert!(one_book(&path).unwrap().is_empty());
    }

    #[test]
    fn tokenize_handles_unicode_letters() {
        let words: Vec<String> = tokenize("Café NAÏVE über—Straße").collect();
        assert_eq!(vec!["café", "naïve", "über", "straße"], words);
    }

    #[test]
    fn tokenize_splits_on_apostrophes_and_hyphens() {
        let words: Vec<String> = tokenize("don't sea-captain").collect();
        assert_eq!(vec!["don", "t", "sea", "captain"], words);
    }

    #[test]
    fn build_index_on_no_files_is_empty() {
        let index = empty_index();
        assert!(index.words.is_empty());
        assert!(index.word_count.is_empty());
        assert!(index.paths.is_empty());
        assert_eq!(0, index.total_words);
        assert_eq!(0, index.skipped);
    }

    #[test]
    fn build_index_ids_match_positions_in_paths() {
        let dir = tempfile::tempdir().unwrap();
        let paths = vec![
            write_book(dir.path(), "a.txt", "apple apple"),
            write_book(dir.path(), "b.txt", "banana"),
            write_book(dir.path(), "c.txt", "cherry apple"),
        ];
        let index = build_index(&paths);

        assert_eq!(paths, index.paths);
        assert_eq!(Some(&2), index.words["apple"].get(&0));
        assert_eq!(Some(&1), index.words["apple"].get(&2));
        assert_eq!(None, index.words["apple"].get(&1));
        assert_eq!(Some(&1), index.words["banana"].get(&1));
        assert_eq!(2, index.word_count[&0]);
        assert_eq!(1, index.word_count[&1]);
        assert_eq!(2, index.word_count[&2]);
        assert_eq!(5, index.total_words);
    }

    #[test]
    fn build_index_gives_the_same_result_every_time() {
        let dir = tempfile::tempdir().unwrap();
        let paths: Vec<PathBuf> = (0..40)
            .map(|i| write_book(dir.path(), &format!("{i}.txt"), &format!("word{i} common {i}")))
            .collect();
        let first = build_index(&paths);
        let second = build_index(&paths);
        assert_eq!(first.words, second.words);
        assert_eq!(first.word_count, second.word_count);
        assert_eq!(first.total_words, second.total_words);
    }

    #[test]
    fn build_index_matches_adding_books_one_by_one() {
        let dir = tempfile::tempdir().unwrap();
        let paths = vec![
            write_book(dir.path(), "a.txt", "call me ishmael"),
            write_book(dir.path(), "b.txt", "it was the best of times"),
            write_book(dir.path(), "c.txt", "the whale the sea"),
        ];
        let built = build_index(&paths);

        let mut added = empty_index();
        for path in &paths {
            added.add_book(path.clone()).unwrap();
        }

        assert_eq!(built.words, added.words);
        assert_eq!(built.word_count, added.word_count);
        assert_eq!(built.paths, added.paths);
        assert_eq!(built.total_words, added.total_words);
    }

    #[test]
    fn add_counts_gives_sequential_ids() {
        let mut index = empty_index();
        let mut counts = HashMap::new();
        counts.insert("whale".to_string(), 3);

        assert_eq!(0, index.add_counts(PathBuf::from("a.txt"), counts.clone()));
        assert_eq!(1, index.add_counts(PathBuf::from("b.txt"), counts.clone()));
        assert_eq!(2, index.add_counts(PathBuf::from("c.txt"), counts));
        assert_eq!(9, index.total_words);
        assert_eq!(3, index.words["whale"].len());
    }

    #[test]
    fn add_counts_with_no_words_still_records_the_path() {
        let mut index = empty_index();
        let id = index.add_counts(PathBuf::from("empty.txt"), HashMap::new());
        assert_eq!(0, id);
        assert_eq!(1, index.paths.len());
        assert!(index.word_count.is_empty());
    }

    #[test]
    fn add_book_that_fails_leaves_the_index_unchanged() {
        let dir = tempfile::tempdir().unwrap();
        let mut index = build_index(&[write_book(dir.path(), "a.txt", "one two")]);

        assert!(index.add_book(PathBuf::from("./no/such/book.txt")).is_err());
        assert_eq!(1, index.paths.len());
        assert_eq!(1, index.word_count.len());
        assert_eq!(2, index.total_words);
    }
}

