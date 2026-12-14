use anyhow::Context;
use std::path::PathBuf;
use walkdir::WalkDir;

pub fn text_files(path: &str) -> Vec<PathBuf> {
    WalkDir::new(path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file() && e.file_name().to_string_lossy().ends_with(".txt"))
        .map(|e| e.into_path())
        .collect()
}

pub fn _word_count(path: &PathBuf) -> anyhow::Result<usize> {
    let total_count = std::fs::read_to_string(path)
        .with_context(|| format!("could not read {}", path.display()))?
        .split(|x: char| !x.is_alphanumeric())
        .filter(|x| !x.is_empty())
        .count();
    Ok(total_count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_files_finds_only_txt_files_in_all_subfolders() {
        let dir = tempfile::tempdir().unwrap();
        let nested = dir.path().join("a").join("b");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::write(dir.path().join("top.txt"), "x").unwrap();
        std::fs::write(nested.join("deep.txt"), "x").unwrap();
        std::fs::write(dir.path().join("notes.md"), "x").unwrap();
        std::fs::write(dir.path().join("data.txt.bak"), "x").unwrap();
        std::fs::create_dir(dir.path().join("folder.txt")).unwrap();

        let mut names: Vec<String> = text_files(dir.path().to_str().unwrap())
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(vec!["deep.txt", "top.txt"], names);
    }

    #[test]
    fn text_files_on_missing_folder_is_empty() {
        assert!(text_files("./no/such/folder").is_empty());
    }

    #[test]
    fn text_files_on_empty_folder_is_empty() {
        let dir = tempfile::tempdir().unwrap();
        assert!(text_files(dir.path().to_str().unwrap()).is_empty());
    }

    #[test]
    fn word_count_counts_words() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.txt");
        std::fs::write(&path, "Call me Ishmael. Some years ago").unwrap();
        assert_eq!(6, _word_count(&path).unwrap());
    }
}

