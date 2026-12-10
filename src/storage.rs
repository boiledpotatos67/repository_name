use crate::index::Index;
use anyhow::Context;

pub fn save_index(index: &Index, file_path: &str) -> anyhow::Result<()> {
    let encode = bincode::serde::encode_to_vec(index, bincode::config::standard())?;
    std::fs::write(file_path, encode)?;
    Ok(())
}

pub fn load_index(file_path: &str) -> anyhow::Result<Index> {
    let bytes = std::fs::read(file_path).with_context(|| {
        "index file not found, you need to run indexer first.\n use this command to run indexer : cargo run --release --bin indexer -- <dir_name>
            "
    })?;

    let (index, _) =
        bincode::serde::decode_from_slice::<Index, _>(&bytes, bincode::config::standard())?;

    Ok(index)
}
