use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn boiled(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_boiled"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn library() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let books = dir.path().join("books");
    std::fs::create_dir(&books).unwrap();
    std::fs::write(books.join("moby.txt"), "the whale the white whale the sea ship").unwrap();
    std::fs::write(books.join("pride.txt"), "the truth universally acknowledged").unwrap();
    std::fs::write(books.join("war.txt"), "the war and the peace and the ship").unwrap();

    let extra = dir.path().join("extra");
    std::fs::create_dir(&extra).unwrap();
    std::fs::write(extra.join("holmes.txt"), "sherlock holmes and doctor watson").unwrap();
    std::fs::write(extra.join("dracula.txt"), "count dracula and the castle").unwrap();
    dir
}

#[test]
fn index_then_search_finds_the_right_book() {
    let dir = library();
    let index = boiled(dir.path(), &["index", "books"]);
    assert!(index.status.success());
    assert!(dir.path().join("index.bin").exists());

    let search = boiled(dir.path(), &["search", "whale"]);
    assert!(search.status.success());
    let out = stdout(&search);
    assert!(out.contains("rank : 1"));
    assert!(out.contains("moby.txt"));
    assert!(!out.contains("pride.txt"));
    assert!(out.contains("searched 3 books"));
}

#[test]
fn search_ranks_the_best_match_first() {
    let dir = library();
    boiled(dir.path(), &["index", "books"]);
    let out = stdout(&boiled(dir.path(), &["search", "white whale ship"]));
    let first = out.lines().next().unwrap();
    assert!(first.contains("moby.txt"));
}

#[test]
fn search_with_no_match_says_so() {
    let dir = library();
    boiled(dir.path(), &["index", "books"]);
    let search = boiled(dir.path(), &["search", "zzqx"]);
    assert!(search.status.success());
    assert!(stdout(&search).contains("no result found"));
}

#[test]
fn index_on_a_missing_folder_fails() {
    let dir = library();
    let index = boiled(dir.path(), &["index", "nope"]);
    assert!(!index.status.success());
    assert!(stderr(&index).contains("not a folder"));
    assert!(!dir.path().join("index.bin").exists());
}

#[test]
fn search_without_an_index_fails_with_a_hint() {
    let dir = library();
    let search = boiled(dir.path(), &["search", "whale"]);
    assert!(!search.status.success());
    assert!(stderr(&search).contains("index file not found"));
}

#[test]
fn add_makes_new_books_searchable() {
    let dir = library();
    boiled(dir.path(), &["index", "books"]);
    assert!(stdout(&boiled(dir.path(), &["search", "sherlock"])).contains("no result found"));

    let add = boiled(dir.path(), &["add", "extra/holmes.txt"]);
    assert!(add.status.success());
    assert!(stdout(&add).contains("added 1 books, skipped 0"));
    assert!(stdout(&add).contains("index now has 4 books"));

    let out = stdout(&boiled(dir.path(), &["search", "sherlock"]));
    assert!(out.contains("holmes.txt"));
}

#[test]
fn add_accepts_files_and_folders_and_skips_duplicates() {
    let dir = library();
    boiled(dir.path(), &["index", "books"]);
    let add = boiled(
        dir.path(),
        &["add", "extra/holmes.txt", "extra", "extra/holmes.txt", "missing.txt"],
    );
    assert!(add.status.success());
    let out = stdout(&add);
    assert!(out.contains("added 2 books, skipped 3"));
    assert!(out.contains("index now has 5 books"));
    assert!(stderr(&add).contains("already in the index"));
    assert!(stderr(&add).contains("not a file or folder"));
}

#[test]
fn adding_the_same_books_again_adds_nothing() {
    let dir = library();
    boiled(dir.path(), &["index", "books"]);
    boiled(dir.path(), &["add", "extra"]);
    let again = boiled(dir.path(), &["add", "extra"]);
    assert!(stdout(&again).contains("added 0 books, skipped 2"));
    assert!(stdout(&again).contains("index now has 5 books"));
}

#[test]
fn add_needs_at_least_one_path() {
    let dir = library();
    let add = boiled(dir.path(), &["add"]);
    assert!(!add.status.success());
}

#[test]
fn index_file_option_works_before_and_after_the_command() {
    let dir = library();
    let custom: PathBuf = dir.path().join("custom.bin");
    let custom = custom.to_str().unwrap();

    assert!(boiled(dir.path(), &["--index-file", custom, "index", "books"]).status.success());
    assert!(Path::new(custom).exists());
    assert!(!dir.path().join("index.bin").exists());

    let out = stdout(&boiled(dir.path(), &["search", "whale", "--index-file", custom]));
    assert!(out.contains("moby.txt"));

    let default = boiled(dir.path(), &["search", "whale"]);
    assert!(!default.status.success());
}

#[test]
fn unreadable_books_are_skipped_while_indexing() {
    let dir = library();
    std::fs::write(dir.path().join("books").join("broken.txt"), [0xff, 0xfe, 0x80]).unwrap();
    let index = boiled(dir.path(), &["index", "books"]);
    assert!(index.status.success());
    assert!(stderr(&index).contains("skipping"));
    assert!(stdout(&boiled(dir.path(), &["search", "whale"])).contains("moby.txt"));
}

#[test]
fn help_lists_every_command() {
    let dir = library();
    let help = stdout(&boiled(dir.path(), &["--help"]));
    assert!(help.contains("index"));
    assert!(help.contains("search"));
    assert!(help.contains("add"));
    assert!(help.contains("--index-file"));
}
