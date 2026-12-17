rust projects, built while learning systems programming.

| project | what it is |
|---|---|
| [boiled](boiled/) | a tiny full text search engine: parallel indexing, bm25 ranking, live adds, benchmarks |
| [spud](spud/) | a toy async runtime built from scratch: `block_on`, a timer future, and an executor |

this is a cargo workspace. from the root:

```sh
cargo build --workspace
cargo test --workspace
cargo run -p boiled -- --help
cargo run -p spud
```
