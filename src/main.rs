use anyhow::ensure;
use boiled::corpus::text_files;
use boiled::index::build_index;
use boiled::search::search;
use boiled::storage::{load_index, save_index};
use clap::{Parser, Subcommand};
use std::path::{Path, PathBuf};
use std::time::Instant;

/// a tiny full text search
///
/// index a folder of .txt files once, then search it as many times as you like.
/// results are ranked with bm25.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// build the index from a folder of .txt files and save it to index.bin
    ///
    /// walks the folder (subfolders too), reads every .txt file,
    /// counts the words and writes the whole thing to index.bin in the
    /// current directory. files that can't be read are skipped with a warning.
    ///
    /// example: boiled index small
    Index {
        /// folder with the .txt files you want to search later
        path: String,
    },

    /// search the saved index and show the top 10 books
    ///
    /// needs index.bin in the current directory, so run `boiled index` first.
    /// the query is split into words the same way the books were, so case
    /// and punctuation don't matter. put multi word queries in quotes.
    ///
    /// example: boiled search "white whale"
    Search {
        /// word or words to look for
        query: String,
    },

    /// add one .txt file to the saved index without rebuilding it
    ///
    /// loads index.bin, counts the words of the new file, adds them and saves
    /// index.bin again. the new book shows up in searches right away.
    /// a file that is already in the index (same path) is not added twice.
    ///
    /// example: boiled add extra/pg1661.txt
    Add {
        /// the .txt file to add
        path: String,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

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
            save_index(&index, "index.bin")?;

            println!("index.bin size : {}", std::fs::metadata("index.bin")?.len());
            println!("saved index in {:.2}", duration.elapsed().as_secs_f64());
        }
        Command::Search { query } => {
            let duration = Instant::now();
            let index = load_index("index.bin")?;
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
        Command::Add { path } => {
            ensure!(
                Path::new(&path).is_file(),
                "{} is not a file (missing, or a directory)",
                path
            );
            let duration = Instant::now();
            let mut index = load_index("index.bin")?;
            let file = PathBuf::from(&path);
            ensure!(
                !index.paths.contains(&file),
                "{} is already in the index",
                path
            );

            let book = index.add_book(file)?;
            save_index(&index, "index.bin")?;

            println!("added {} as book {}", path, book);
            println!(
                "index now has {} books, saved in {:.2} seconds",
                index.paths.len(),
                duration.elapsed().as_secs_f64()
            );
        }
    }
    Ok(())
}
