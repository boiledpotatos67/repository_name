a tiny full text search for plain text books with an inverted index.

index a folder of `.txt` files once, then search it as many times as you like.
results are ranked with bm25.

## install

```sh
cargo install --path .
```

this puts a `boiled` command in `~/.cargo/bin`. everything below also works with `cargo run --release --` instead of `boiled`.

## usage

```sh
# build the index (writes index.bin in the current directory, with a progress bar)
boiled index <folder>

# search it
boiled search "white whale"

# add more books without rebuilding: files, folders, or both
boiled add <file.txt> <folder> ...

# use an index somewhere else (works with every command)
boiled --index-file ~/books.bin search "white whale"

# see all options
boiled --help
```

`add` loads the index once, counts the new books in parallel and saves once at the end.
files that are already in the index (same path) or can't be read are skipped with a warning.

## tests

```sh
cargo test --release
```

58 tests: unit tests next to the code in `src/`, and end-to-end tests in `tests/cli.rs` that run the real `boiled` binary.
most of them build tiny books in a temporary folder. 7 use `small/` (50 books, not in the repo) and need that folder to exist.

example output:

```
rank : 1, file_name : "corpus/moby_dick.txt", score : 4.89591
rank : 2, file_name : "corpus/pg2701.txt", score : 4.89591
rank : 3, file_name : "corpus/pg2489.txt", score : 4.89579
...
searched 4679 books in 0.44 seconds
```

## benchmarks

full corpus: 4740 books from project gutenberg (about 1.8 GB), 338,792,517 words, 880,662 unique words, 61 files skipped.
measured on a 6 core mac with 8 GB ram, page cache warmed, one run each.

| version | time | speedup | peak memory |
|---|---|---|---|
| baseline | 27.6 s | 1.0× | 1.2 GB |
| crossbeam (1 worker) | 19.6 s | 1.4× | 1.2 GB |
| parllel (rayon + serial merge) | 10.3 s (4.9 count + 5.4 merge) | 2.7× | 1.8 GB |
| mutex (per-book lock) | 9.3 s (4.8 + 4.5) | 3.0× | 2.2 GB |
| fold_reduce | 9.1 s | 3.0× | 2.5 GB |
| **crossbeam_parllel** | **6.7 s** | **4.1×** | **1.2 GB** |
| `boiled index` (build + save) | 9.4 s | — | 2.3 GB, index.bin 124 MB |
| `boiled search "white whale"` | 0.44 s | — | 1.3 GB |

every version produces the same counts, so the parallel ones are correct, not just fast.

`boiled index` has since moved to the crossbeam_parllel design (one worker per core, bounded channels,
merging while the workers are still counting): **8.4 s and 1.5 GB**, down from 9.4 s and 2.3 GB.

each version lives in `src/bin/` and can be run on its own:

```sh
cargo run --release --bin baseline -- <folder>
cargo run --release --bin parllel -- <folder>
cargo run --release --bin mutex -- <folder>
cargo run --release --bin fold_reduce -- <folder>
cargo run --release --bin crossbeam -- <folder>
cargo run --release --bin crossbeam_parllel -- <folder>
```

## concurrent searches and live adds

`src/bin/concurrent.rs` shares one in-memory index between threads as `Arc<RwLock<Index>>`:
n searcher threads search it in a loop for 5 seconds (8 queries, from "zzqx" to "the old man and the sea"),
while one writer thread adds the 20 books in `extra/` (one every 200 ms).
the writer counts each book with **no lock held** and only takes the write lock for the inserts.
after the run every added book is searchable.

`src/bin/concurrent_mutex.rs` is the same program with `Mutex` instead of `RwLock`.

```sh
cargo run --release --bin concurrent -- 4        # 4 searchers
cargo run --release --bin concurrent_mutex -- 4
```

measured on the `small` index (50 books), median of 3 runs each.

### rwlock vs mutex

| searchers | rwlock searches/s | mutex searches/s | rwlock advantage |
|---|---|---|---|
| 1 | 337,089 | 329,476 | 1.0× |
| 2 | 514,909 | 266,227 | 1.9× |
| 4 | 733,672 | 214,133 | 3.4× |
| 6 | 906,970 | 205,595 | 4.4× |

- with 1 searcher there is nobody to compete with, so the two locks are the same.
- rwlock scales because readers really search at the same time. not 6× though, every `read()` still updates a shared counter inside the lock.
- mutex gets *slower* as threads are added: threads fight over the lock and every handover costs time.

### holding the lock too long (4 searchers, rwlock)

| run | searches/s | writer max wait to get the lock | writer lock held |
|---|---|---|---|
| normal | ~731k | ~0.18 ms | inserts only (not measured) |
| A1: searcher sleeps 1 ms **inside** the read lock | ~3.0k | ~22 ms | inserts only |
| A2: searcher sleeps 1 ms **after** dropping it | ~3.0k | ~0.0025 ms | inserts only |
| B: writer counts the book **inside** the write lock | ~686k | ~0.15 ms | avg 6.2 ms, max 19 ms |

- **A1:** every search holds the lock for over 1 ms of nothing. throughput collapses (a 1 ms sleep is really ~1.3 ms on macos, so ~750 searches/s per thread) and the writer has to wait for a moment when all 4 readers are out at once: ~22 ms, the start of writer starvation.
- **A2:** exactly the same work and the same throughput as A1, but the lock is free during the sleep. the writer wait drops from ~22 ms to ~2.5 µs, about 9,000× less. *how long a lock is held matters more than which lock you pick.*
- **B:** the writer's *wait* doesn't change, because it only depends on the readers, and they didn't change. what changes is how long the writer *holds* the lock: reading and tokenizing a book takes ~6 ms, and the searchers are blocked for all of it, so searches/s drops. only ~6% here because it's just 20 books; a writer adding books nonstop would block searches most of the time.

do slow work (reading files, tokenizing, printing, sending) **outside** the lock, and hold it only for the actual read or insert.
