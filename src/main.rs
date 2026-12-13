mod chunks;
mod config;
mod data;
mod ingest;

use crate::config::Config;
use crate::ingest::{files, read_file};
use std::path::Path;

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let c: Config = Config::try_default()?;
    let files = files(Path::new(&c.local_doc_base));
    for e in files {
        let doc = read_file(&e).await?;
        println!("{} -> {}", doc.source_url, doc.content);
    }
    Ok(())
}
