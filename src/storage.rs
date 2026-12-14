use crate::index::Index;
use anyhow::Context;

pub fn save_index(index: &Index, file_path: &str) -> anyhow::Result<()> {
    let encode = bincode::serde::encode_to_vec(index, bincode::config::standard())?;
    std::fs::write(file_path, encode)?;
    Ok(())
}

pub fn load_index(file_path: &str) -> anyhow::Result<Index> {
    let bytes = std::fs::read(file_path).with_context(|| {
        "index file not found, you need to run indexer first.\n use this command to run indexer : cargo run --release -- index <dir_name>"
    })?;

    let (index, _) =
        bincode::serde::decode_from_slice::<Index, _>(&bytes, bincode::config::standard())?;

    Ok(index)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::text_files;
    use crate::index::build_index;

    #[test]
    fn save_then_load_gives_the_same_index() {
        let index = build_index(&text_files("./small/"));
        let file = std::env::temp_dir().join("boiled_round_trip_test.bin");
        let file = file.to_str().unwrap();

        save_index(&index, file).unwrap();
        let loaded = load_index(file).unwrap();
        std::fs::remove_file(file).unwrap();

        assert_eq!(index.words, loaded.words);
        assert_eq!(index.word_count, loaded.word_count);
        assert_eq!(index.paths, loaded.paths);
        assert_eq!(index.total_words, loaded.total_words);
        assert_eq!(index.skipped, loaded.skipped);
    }

    #[test]
    fn missing_file_gives_an_error() {
        assert!(load_index("./this_file_does_not_exist.bin").is_err());
    }

    #[test]
    fn empty_index_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("empty.bin");
        let file = file.to_str().unwrap();

        save_index(&build_index(&[]), file).unwrap();
        let loaded = load_index(file).unwrap();
        assert!(loaded.words.is_empty());
        assert!(loaded.paths.is_empty());
    }

    #[test]
    fn saving_again_overwrites_the_old_index() {
        let dir = tempfile::tempdir().unwrap();
        let book = dir.path().join("a.txt");
        std::fs::write(&book, "whale").unwrap();
        let file = dir.path().join("index.bin");
        let file = file.to_str().unwrap();

        save_index(&build_index(&[]), file).unwrap();
        save_index(&build_index(&[book]), file).unwrap();
        let loaded = load_index(file).unwrap();
        assert_eq!(1, loaded.paths.len());
        assert!(loaded.words.contains_key("whale"));
    }

    #[test]
    fn corrupt_file_is_an_error_not_a_panic() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("corrupt.bin");
        std::fs::write(&file, b"this is not an index").unwrap();
        assert!(load_index(file.to_str().unwrap()).is_err());
    }

    #[test]
    fn truncated_file_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let book = dir.path().join("a.txt");
        std::fs::write(&book, "call me ishmael some years ago").unwrap();
        let file = dir.path().join("index.bin");
        let file = file.to_str().unwrap();

        save_index(&build_index(&[book]), file).unwrap();
        let bytes = std::fs::read(file).unwrap();
        std::fs::write(file, &bytes[..bytes.len() / 2]).unwrap();
        assert!(load_index(file).is_err());
    }

    #[test]
    fn saving_into_a_missing_folder_is_an_error() {
        let index = build_index(&[]);
        assert!(save_index(&index, "./no/such/folder/index.bin").is_err());
    }

    #[test]
    fn missing_index_error_tells_you_what_to_run() {
        let error = load_index("./this_file_does_not_exist.bin").unwrap_err();
        assert!(error.to_string().contains("index"));
    }
}

