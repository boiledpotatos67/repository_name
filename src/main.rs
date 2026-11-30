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

fn main() {
    let result = text_files("./corpus");
    println!("{:?}", result);
}
