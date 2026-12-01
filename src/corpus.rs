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
