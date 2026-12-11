a tiny full text search for plain text books with an inverted index.

index a folder of `.txt` files once, then search it as many times as you like.
results are ranked with bm25.

## usage

```sh
# build the index (writes index.bin in the current directory)
cargo run --release -- index <folder>

# search it
cargo run --release -- search "white whale"

# see all options
cargo run --release -- --help
```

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
