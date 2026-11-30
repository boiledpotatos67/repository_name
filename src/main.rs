use walkdir::WalkDir;

fn main() {
    for entry in WalkDir::new("./corpus").into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() && entry.file_name().to_string_lossy().ends_with(".txt") {
            println!("{}", entry.path().display());
        }
    }
}
