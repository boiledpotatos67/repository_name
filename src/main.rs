use std::path::PathBuf;
use walkdir::WalkDir;

fn text_files(path: &str) -> Vec<PathBuf> {
    WalkDir::new(path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file() && e.file_name().to_string_lossy().ends_with(".txt"))
        .map(|e| e.into_path())
        .collect()
}

fn word_count(path: &PathBuf) -> usize {
    std::fs::read_to_string(path)
        .unwrap()
        .split(|x: char| !x.is_alphanumeric())
        .filter(|x| !x.is_empty())
        .count()
}

fn main() {
    let result = text_files("./corpus");

    for path in result {
        let count = word_count(&path);
        println!("{:?}, {}", path, count);
    }
}
