use anyhow::ensure;
use boiled::corpus::text_files;
use boiled::index::{build_index, one_book};
use boiled::search::search;
use boiled::storage::{load_index, save_index};
use clap::{Parser, Subcommand};
use rayon::prelude::*;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// a tiny full text search
///
/// index a folder of .txt files once, then search it as many times as you like.
/// results are ranked with bm25.
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// where the index is saved and loaded from
    #[arg(long, global = true, default_value = "index.bin")]
    index_file: String,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// build the index from a folder of .txt files and save it
    ///
    /// walks the folder (subfolders too), reads every .txt file,
    /// counts the words and writes the whole thing to the index file
    /// (index.bin in the current directory unless --index-file says otherwise).
    /// files that can't be read are skipped with a warning.
    ///
    /// example: boiled index small
    Index {
        /// folder with the .txt files you want to search later
        path: String,
    },

    /// search the saved index and show the top 10 books
    ///
    /// needs an index file, so run `boiled index` first.
    /// the query is split into words the same way the books were, so case
    /// and punctuation don't matter. put multi word queries in quotes.
    ///
    /// example: boiled search "white whale"
    Search {
        /// word or words to look for
        query: String,
    },

    /// add .txt files or folders to the saved index without rebuilding it
    ///
    /// loads the index once, counts the new books in parallel, adds them and
    /// saves once at the end. folders are walked like `boiled index` does.
    /// files already in the index (same path) are skipped, and so are files
    /// that can't be read.
    ///
    /// example: boiled add extra/pg1661.txt more_books/
    Add {
        /// one or more .txt files or folders to add
        #[arg(required = true)]
        paths: Vec<String>,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let index_file = cli.index_file;

    match cli.command {
        Command::Index { path } => {
            ensure!(
                Path::new(&path).is_dir(),
                "{} is not a folder (missing, or not a directory)",
                path
            );
            let duration = Instant::now();
            let paths = text_files(&path);
            let index = build_index(&paths);
            save_index(&index, &index_file)?;

            println!(
                "{} size : {}",
                index_file,
                std::fs::metadata(&index_file)?.len()
            );
            println!("saved index in {:.2}", duration.elapsed().as_secs_f64());
        }
        Command::Search { query } => {
            let duration = Instant::now();
            let index = load_index(&index_file)?;
            let vector = search(&index, &query);
            if vector.is_empty() {
                println!("no result found");
            } else {
                for (rank, item) in vector.iter().enumerate().take(10) {
                    println!(
                        "rank : {}, file_name : {:?}, score : {:.5}",
                        rank + 1,
                        index.paths[item.0],
                        item.1
                    );
                }
            }

            println!(
                "searched {} books in {:.2} seconds",
                index.word_count.len(),
                duration.elapsed().as_secs_f64()
            );
        }
        Command::Add { paths } => {
            let duration = Instant::now();
            let mut index = load_index(&index_file)?;

            let mut files = Vec::new();
            let mut skipped = 0;
            for path in &paths {
                let p = Path::new(path);
                if p.is_dir() {
                    files.extend(text_files(path));
                } else if p.is_file() {
                    files.push(PathBuf::from(path));
                } else {
                    eprintln!("Warning: skipping {}, not a file or folder", path);
                    skipped += 1;
                }
            }

            let existing: HashSet<&PathBuf> = index.paths.iter().collect();
            let mut seen = HashSet::new();
            let mut new_files = Vec::new();
            for file in files {
                if existing.contains(&file) || !seen.insert(file.clone()) {
                    eprintln!("Warning: skipping {:?}, already in the index", file);
                    skipped += 1;
                } else {
                    new_files.push(file);
                }
            }

            let counted: Vec<_> = new_files
                .into_par_iter()
                .map(|file| {
                    let counts = one_book(&file);
                    (file, counts)
                })
                .collect();

            let mut added = 0;
            for (file, counts) in counted {
                match counts {
                    Ok(counts) => {
                        index.add_counts(file, counts);
                        added += 1;
                    }
                    Err(e) => {
                        eprintln!("{}", e);
                        skipped += 1;
                    }
                }
            }

            if added > 0 {
                save_index(&index, &index_file)?;
            }

            println!("added {} books, skipped {}", added, skipped);
            println!(
                "index now has {} books, done in {:.2} seconds",
                index.paths.len(),
                duration.elapsed().as_secs_f64()
            );
        }
    }
    Ok(())
}
